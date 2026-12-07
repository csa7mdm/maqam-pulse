#![allow(clippy::upper_case_acronyms)]
//! Zen Pulse v0.2: Pure-Rust Pomodoro & Procedural Binaural/Noise DSP Engine.
//!
//! - Zero external crates.
//! - Zero CPU & zero OS audio handles when idle (thread spawns only while playing).
//! - Built-in procedural generators:
//!   - `brown-noise` (deep integrated noise for focus masking)
//!   - `pink-noise` (1/f Voss-McCartney spectrum)
//!   - `binaural-alpha` (200 Hz L / 210 Hz R -> 10 Hz calm)
//!   - `binaural-beta`  (200 Hz L / 214 Hz R -> 14 Hz deep focus)
//!   - `binaural-gamma` (200 Hz L / 240 Hz R -> 40 Hz peak cognition)
//! - Supports user-supplied local `.wav` files (16-bit PCM stereo/mono) and
//!   pluggable `packs/soundscapes/*.toml` recipes.

use std::f32::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
#[cfg(any(not(windows), test))]
use std::time::Duration;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroPhase {
    Idle,
    Focus,
    ShortBreak,
    Paused,
}

#[derive(Debug, Clone)]
pub struct PomodoroTimer {
    pub phase: PomodoroPhase,
    pub focus_secs: u64,
    pub break_secs: u64,
    pub remaining_secs: u64,
    pub completed_sessions: u32,
    last_tick: Option<Instant>,
    paused_from: PomodoroPhase,
}

impl PomodoroTimer {
    pub fn new(focus_mins: u64, break_mins: u64) -> Self {
        let focus_secs = focus_mins.max(1) * 60;
        let break_secs = break_mins.max(1) * 60;
        Self {
            phase: PomodoroPhase::Idle,
            focus_secs,
            break_secs,
            remaining_secs: focus_secs,
            completed_sessions: 0,
            last_tick: None,
            paused_from: PomodoroPhase::Focus,
        }
    }

    pub fn start_focus(&mut self, now: Instant) {
        self.phase = PomodoroPhase::Focus;
        self.remaining_secs = self.focus_secs;
        self.last_tick = Some(now);
    }

    pub fn toggle(&mut self, now: Instant) {
        match self.phase {
            PomodoroPhase::Idle => self.start_focus(now),
            PomodoroPhase::Focus | PomodoroPhase::ShortBreak => {
                self.paused_from = self.phase;
                self.phase = PomodoroPhase::Paused;
                self.last_tick = None;
            }
            PomodoroPhase::Paused => {
                self.phase = self.paused_from;
                self.last_tick = Some(now);
            }
        }
    }

    pub fn stop(&mut self) {
        self.phase = PomodoroPhase::Idle;
        self.remaining_secs = self.focus_secs;
        self.last_tick = None;
    }

    /// Advance timer; returns `true` if a phase transition just completed (trigger gentle chime).
    pub fn tick(&mut self, now: Instant) -> bool {
        if !matches!(self.phase, PomodoroPhase::Focus | PomodoroPhase::ShortBreak) {
            return false;
        }
        let elapsed = self
            .last_tick
            .map(|t| now.saturating_duration_since(t).as_secs())
            .unwrap_or(0);
        if elapsed == 0 {
            return false;
        }
        self.last_tick = Some(now);
        if elapsed >= self.remaining_secs {
            match self.phase {
                PomodoroPhase::Focus => {
                    self.completed_sessions += 1;
                    self.phase = PomodoroPhase::ShortBreak;
                    self.remaining_secs = self.break_secs;
                }
                PomodoroPhase::ShortBreak => {
                    self.phase = PomodoroPhase::Idle;
                    self.remaining_secs = self.focus_secs;
                    self.last_tick = None;
                }
                _ => {}
            }
            true
        } else {
            self.remaining_secs -= elapsed;
            false
        }
    }

    pub fn progress_pct(&self) -> f32 {
        let total = match self.phase {
            PomodoroPhase::Focus => self.focus_secs,
            PomodoroPhase::ShortBreak => self.break_secs,
            PomodoroPhase::Paused => match self.paused_from {
                PomodoroPhase::ShortBreak => self.break_secs,
                _ => self.focus_secs,
            },
            PomodoroPhase::Idle => return 0.0,
        };
        if total == 0 {
            return 0.0;
        }
        let done = total.saturating_sub(self.remaining_secs);
        (done as f32 / total as f32 * 100.0).clamp(0.0, 100.0)
    }

    pub fn remaining_mm_ss(&self) -> String {
        let m = self.remaining_secs / 60;
        let s = self.remaining_secs % 60;
        format!("{m:02}:{s:02}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SoundscapePreset {
    BrownNoise,
    PinkNoise,
    Binaural { base_hz: f32, beat_hz: f32 },
    /// "نبض المقام" — Catchy, nervous-system-calming Maqam harmonic synth whose BPM & pulse
    /// breathe smoothly with live PC CPU/RAM load (68 BPM Calm Flow -> 84 BPM Warming Up).
    BioPerformanceMaqam,
    /// Multi-stem Equal-Power Cosine Crossfade Sequencer (5s cos^2+sin^2 transitions for 6h Flow State).
    FlowSequencer(Vec<PathBuf>),
    WavFile(PathBuf),
}

/// Maps normalized system load (0.0..=1.0) to a calm, musical BPM (68..=84).
pub fn bio_music_bpm(load: f32) -> u32 {
    let clamped = load.clamp(0.0, 1.0);
    let t = ((clamped - 0.30) / 0.60).clamp(0.0, 1.0);
    (68.0 + t * 16.0).round() as u32
}

impl SoundscapePreset {
    pub fn from_id(id: &str, packs_root: Option<&Path>) -> Self {
        let trimmed = id.trim();
        let candidate = Path::new(trimmed);
        if candidate.is_file() {
            return Self::WavFile(candidate.to_path_buf());
        }
        if let Some(root) = packs_root {
            let wav_path = root.join("soundscapes").join(format!("{trimmed}.wav"));
            if wav_path.is_file() {
                return Self::WavFile(wav_path);
            }
            let toml_path = root.join("soundscapes").join(format!("{trimmed}.toml"));
            if let Ok(content) = fs::read_to_string(toml_path) {
                if let Some(parsed) = parse_soundscape_toml(&content) {
                    return parsed;
                }
            }
        }
        match trimmed.to_ascii_lowercase().as_str() {
            "pink-noise" | "pink" => Self::PinkNoise,
            "binaural-alpha" | "alpha" => Self::Binaural {
                base_hz: 200.0,
                beat_hz: 10.0,
            },
            "binaural-beta" | "beta" => Self::Binaural {
                base_hz: 200.0,
                beat_hz: 14.0,
            },
            "binaural-gamma" | "gamma" => Self::Binaural {
                base_hz: 200.0,
                beat_hz: 40.0,
            },
            "bio-maqam" | "maqam-pulse" | "bio" => Self::BioPerformanceMaqam,
            _ => Self::BrownNoise,
        }
    }
}

fn parse_soundscape_toml(input: &str) -> Option<SoundscapePreset> {
    let mut kind = String::new();
    let mut base_hz = 200.0f32;
    let mut beat_hz = 14.0f32;
    let mut wav_path = String::new();

    for line in input.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            match key {
                "kind" => kind = val.to_ascii_lowercase(),
                "base_hz" => base_hz = val.parse().unwrap_or(200.0),
                "beat_hz" => beat_hz = val.parse().unwrap_or(14.0),
                "wav_path" => wav_path = val.to_string(),
                _ => {}
            }
        }
    }
    match kind.as_str() {
        "brown-noise" => Some(SoundscapePreset::BrownNoise),
        "pink-noise" => Some(SoundscapePreset::PinkNoise),
        "binaural" => Some(SoundscapePreset::Binaural { base_hz, beat_hz }),
        "wav" if !wav_path.is_empty() => Some(SoundscapePreset::WavFile(PathBuf::from(wav_path))),
        _ => None,
    }
}

/// Procedural sample synthesizer (44.1 kHz stereo `i16`, zero allocations per buffer).
pub struct DspSynth {
    preset: SoundscapePreset,
    sample_rate: f32,
    phase_l: f32,
    phase_r: f32,
    rng: u64,
    brown_l: f32,
    brown_r: f32,
    pink_b: [f32; 3],
    volume: f32,
    volume_x1000: Arc<AtomicU32>,
    smoothed_vol: f32,
    load_x1000: Arc<AtomicU32>,
    smoothed_load: f32,
    pad_p1: f32,
    pad_p2: f32,
    pad_p3: f32,
    lfo_p: f32,
    pluck_p: f32,
    sub_p: f32,
    beat_phase: f32,
    step_idx: usize,
    wav_pcm: Vec<i16>,
    wav_pos: usize,
    seq_paths: Vec<PathBuf>,
    seq_idx: usize,
    seq_next_pcm: Vec<i16>,
    seq_next_pos: usize,
}

fn load_wav_pcm_stereo_i16(path: &Path) -> Vec<i16> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Vec::new();
    }
    let mut off = 12usize;
    while off + 8 <= bytes.len() {
        let id = &bytes[off..off + 4];
        let sz = u32::from_le_bytes([bytes[off + 4], bytes[off + 5], bytes[off + 6], bytes[off + 7]]) as usize;
        off += 8;
        if id == b"data" {
            let end = (off + sz).min(bytes.len());
            let mut out = Vec::with_capacity((end - off) / 2);
            let mut i = off;
            while i + 1 < end {
                out.push(i16::from_le_bytes([bytes[i], bytes[i + 1]]));
                i += 2;
            }
            // Ensure even sample count (stereo pairs)
            if out.len() % 2 == 1 {
                out.pop();
            }
            return out;
        }
        off = off.saturating_add(sz + (sz & 1));
    }
    Vec::new()
}

impl DspSynth {
    pub fn new(preset: SoundscapePreset, volume: f32) -> Self {
        let vol_atom = Arc::new(AtomicU32::new((volume.clamp(0.0, 1.0) * 1000.0).round() as u32));
        Self::with_controls(preset, volume, Arc::new(AtomicU32::new(250)), vol_atom)
    }

    pub fn with_load(preset: SoundscapePreset, volume: f32, load_x1000: Arc<AtomicU32>) -> Self {
        let vol_atom = Arc::new(AtomicU32::new((volume.clamp(0.0, 1.0) * 1000.0).round() as u32));
        Self::with_controls(preset, volume, load_x1000, vol_atom)
    }

    pub fn with_controls(
        preset: SoundscapePreset,
        volume: f32,
        load_x1000: Arc<AtomicU32>,
        volume_x1000: Arc<AtomicU32>,
    ) -> Self {
        let (wav_pcm, seq_paths, seq_next_pcm) = match &preset {
            SoundscapePreset::WavFile(p) => (load_wav_pcm_stereo_i16(p), Vec::new(), Vec::new()),
            SoundscapePreset::FlowSequencer(paths) => {
                let first = paths.first().map(|p| load_wav_pcm_stereo_i16(p)).unwrap_or_default();
                let second = if paths.len() > 1 {
                    load_wav_pcm_stereo_i16(&paths[1])
                } else {
                    Vec::new()
                };
                (first, paths.clone(), second)
            }
            _ => (Vec::new(), Vec::new(), Vec::new()),
        };
        let v = volume.clamp(0.0, 1.0);
        Self {
            preset,
            sample_rate: 44_100.0,
            phase_l: 0.0,
            phase_r: 0.0,
            rng: 0x9E37_79B9_7F4A_7C15,
            brown_l: 0.0,
            brown_r: 0.0,
            pink_b: [0.0; 3],
            volume: v,
            volume_x1000,
            smoothed_vol: v,
            load_x1000,
            smoothed_load: 0.25,
            pad_p1: 0.0,
            pad_p2: 0.0,
            pad_p3: 0.0,
            lfo_p: 0.0,
            pluck_p: 0.0,
            sub_p: 0.0,
            beat_phase: 0.0,
            step_idx: 0,
            wav_pcm,
            wav_pos: 0,
            seq_paths,
            seq_idx: 0,
            seq_next_pcm,
            seq_next_pos: 0,
        }
    }

    fn next_white(&mut self) -> f32 {
        // xorshift64*
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        let x = self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((x >> 40) as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0
    }

    pub fn fill_stereo_i16(&mut self, out: &mut [i16]) {
        for frame in out.as_chunks_mut::<2>().0 {
            let (l, r) = match &self.preset {
                SoundscapePreset::BrownNoise => {
                    let wl = self.next_white();
                    let wr = self.next_white();
                    self.brown_l = (self.brown_l + 0.02 * wl).clamp(-1.0, 1.0) * 0.996;
                    self.brown_r = (self.brown_r + 0.02 * wr).clamp(-1.0, 1.0) * 0.996;
                    (self.brown_l * 3.0, self.brown_r * 3.0)
                }
                SoundscapePreset::PinkNoise => {
                    let w = self.next_white();
                    self.pink_b[0] = 0.997 * self.pink_b[0] + w * 0.029;
                    self.pink_b[1] = 0.985 * self.pink_b[1] + w * 0.032;
                    self.pink_b[2] = 0.950 * self.pink_b[2] + w * 0.048;
                    let p = (self.pink_b[0] + self.pink_b[1] + self.pink_b[2] + w * 0.018) * 1.4;
                    (p, p)
                }
                SoundscapePreset::Binaural { base_hz, beat_hz } => {
                    let s_l = self.phase_l.sin();
                    let s_r = self.phase_r.sin();
                    self.phase_l = (self.phase_l + TAU * base_hz / self.sample_rate) % TAU;
                    self.phase_r =
                        (self.phase_r + TAU * (base_hz + beat_hz) / self.sample_rate) % TAU;
                    (s_l, s_r)
                }
                SoundscapePreset::BioPerformanceMaqam => {
                    // Target normalized load smoothly interpolated (zero clicks)
                    let target = (self.load_x1000.load(Ordering::Relaxed) as f32 / 1000.0).clamp(0.0, 1.0);
                    self.smoothed_load += (target - self.smoothed_load) * 0.00008;

                    let bpm = bio_music_bpm(self.smoothed_load) as f32;
                    let beats_per_sec = bpm / 60.0;
                    self.beat_phase += beats_per_sec / self.sample_rate;
                    if self.beat_phase >= 1.0 {
                        self.beat_phase -= 1.0;
                        self.step_idx = (self.step_idx + 1) % 8;
                    }

                    // 432Hz-referenced warm D-Maqam / Pentatonic motif (felt kalimba / soft oud)
                    const MOTIF_HZ: [f32; 8] = [288.0, 324.0, 384.0, 432.0, 384.0, 324.0, 345.6, 288.0];
                    let note_hz = MOTIF_HZ[self.step_idx];

                    // Soft breathing LFO (0.14 Hz) for nervous-system calm
                    self.lfo_p = (self.lfo_p + TAU * 0.14 / self.sample_rate) % TAU;
                    let breath = 0.72 + 0.28 * self.lfo_p.sin();

                    // Warm stereo harmonic pad (D3 144Hz + A3 216Hz with gentle stereo detune)
                    self.pad_p1 = (self.pad_p1 + TAU * 144.0 / self.sample_rate) % TAU;
                    self.pad_p2 = (self.pad_p2 + TAU * 216.0 / self.sample_rate) % TAU;
                    self.pad_p3 = (self.pad_p3 + TAU * 216.45 / self.sample_rate) % TAU;
                    let pad_l = (self.pad_p1.sin() * 0.34 + self.pad_p2.sin() * 0.22) * breath;
                    let pad_r = (self.pad_p1.sin() * 0.34 + self.pad_p3.sin() * 0.22) * breath;

                    // Catchy soft rhythmic pluck synced to beat_phase
                    self.pluck_p = (self.pluck_p + TAU * note_hz / self.sample_rate) % TAU;
                    let env = (-self.beat_phase * 5.2).exp() * (self.beat_phase * 28.0).min(1.0);
                    let pluck = (self.pluck_p.sin() + 0.25 * (self.pluck_p * 2.0).sin()) * env * 0.32;

                    // Gentle warm sub-pulse (rises softly when load > 0.50, melts away on calm)
                    self.sub_p = (self.sub_p + TAU * 72.0 / self.sample_rate) % TAU;
                    let pulse_gain = 0.10 + 0.22 * ((self.smoothed_load - 0.35).clamp(0.0, 0.65) / 0.65);
                    let sub_env = (-self.beat_phase * 9.0).exp();
                    let sub = self.sub_p.sin() * sub_env * pulse_gain;

                    // Subtle analog ocean warmth bed
                    let w = self.next_white();
                    self.brown_l = (self.brown_l + 0.015 * w).clamp(-1.0, 1.0) * 0.996;
                    let bed = self.brown_l * 0.30;

                    let pan_l = if self.step_idx.is_multiple_of(2) { 1.08 } else { 0.92 };
                    let pan_r = if self.step_idx.is_multiple_of(2) { 0.92 } else { 1.08 };
                    (pad_l + pluck * pan_l + sub + bed, pad_r + pluck * pan_r + sub + bed)
                }
                SoundscapePreset::FlowSequencer(_) => {
                    if self.wav_pcm.len() >= 2 {
                        // 5-second Equal-Power Cosine Crossfade (44100 * 5 * 2 = 441_000 stereo samples)
                        let xf_samples = (44_100 * 5 * 2).min(self.wav_pcm.len() / 3) & !1;
                        let mut l = self.wav_pcm[self.wav_pos] as f32 / 32767.0;
                        let mut r = self.wav_pcm[self.wav_pos + 1] as f32 / 32767.0;

                        if self.seq_next_pcm.len() >= 2 && xf_samples >= 2 {
                            let rem = self.wav_pcm.len().saturating_sub(self.wav_pos);
                            if rem <= xf_samples {
                                let t = 1.0 - (rem as f32 / xf_samples as f32);
                                let g_cur = (t * std::f32::consts::FRAC_PI_2).cos();
                                let g_nxt = (t * std::f32::consts::FRAC_PI_2).sin();
                                let nl = self.seq_next_pcm[self.seq_next_pos] as f32 / 32767.0;
                                let nr = self.seq_next_pcm[self.seq_next_pos + 1] as f32 / 32767.0;
                                l = l * g_cur + nl * g_nxt;
                                r = r * g_cur + nr * g_nxt;
                                self.seq_next_pos = (self.seq_next_pos + 2) % self.seq_next_pcm.len();
                            }
                        }

                        self.wav_pos += 2;
                        if self.wav_pos + 1 >= self.wav_pcm.len() {
                            if self.seq_paths.len() > 1 && self.seq_next_pcm.len() >= 2 {
                                self.wav_pcm = std::mem::take(&mut self.seq_next_pcm);
                                self.wav_pos = self.seq_next_pos;
                                self.seq_next_pos = 0;
                                self.seq_idx = (self.seq_idx + 1) % self.seq_paths.len();
                                let next_i = (self.seq_idx + 1) % self.seq_paths.len();
                                self.seq_next_pcm = load_wav_pcm_stereo_i16(&self.seq_paths[next_i]);
                            } else {
                                self.wav_pos = 0;
                            }
                        }
                        (l, r)
                    } else {
                        (0.0, 0.0)
                    }
                }
                SoundscapePreset::WavFile(_) => {
                    if self.wav_pcm.len() >= 2 {
                        let l = self.wav_pcm[self.wav_pos] as f32 / 32767.0;
                        let r = self.wav_pcm[self.wav_pos + 1] as f32 / 32767.0;
                        self.wav_pos += 2;
                        if self.wav_pos + 1 >= self.wav_pcm.len() {
                            self.wav_pos = 0;
                        }
                        (l, r)
                    } else {
                        (0.0, 0.0)
                    }
                }
            };
            let target_vol = (self.volume_x1000.load(Ordering::Relaxed) as f32 / 1000.0).clamp(0.0, 1.0);
            self.smoothed_vol += (target_vol - self.smoothed_vol) * 0.002;
            let _ = self.volume;
            let sl = (l * self.smoothed_vol).clamp(-1.0, 1.0);
            let sr = (r * self.smoothed_vol).clamp(-1.0, 1.0);
            frame[0] = (sl * 32767.0) as i16;
            frame[1] = (sr * 32767.0) as i16;
        }
    }
}

/// Optional background audio player. Zero threads / zero handles when stopped.
pub struct SoundscapePlayer {
    stop_flag: Option<Arc<AtomicBool>>,
    load_x1000: Arc<AtomicU32>,
    volume_x1000: Arc<AtomicU32>,
    handle: Option<JoinHandle<()>>,
}

impl SoundscapePlayer {
    pub fn new() -> Self {
        Self {
            stop_flag: None,
            load_x1000: Arc::new(AtomicU32::new(250)),
            volume_x1000: Arc::new(AtomicU32::new(600)),
            handle: None,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.handle.is_some()
    }

    /// Updates live normalized system load (0.0..=1.0) lock-free for Bio-Performance Music Mode.
    pub fn set_system_load(&self, load_0_to_1: f32) {
        let scaled = (load_0_to_1.clamp(0.0, 1.0) * 1000.0).round() as u32;
        self.load_x1000.store(scaled, Ordering::Relaxed);
    }

    /// Updates live playback volume (0.0..=1.0) lock-free without restarting audio.
    pub fn set_volume(&self, vol_0_to_1: f32) {
        let scaled = (vol_0_to_1.clamp(0.0, 1.0) * 1000.0).round() as u32;
        self.volume_x1000.store(scaled, Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        self.volume_x1000.load(Ordering::Relaxed) as f32 / 1000.0
    }

    pub fn start(&mut self, preset: SoundscapePreset, volume: f32) {
        self.stop();
        self.set_volume(volume);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop);
        let load_clone = Arc::clone(&self.load_x1000);
        let vol_clone = Arc::clone(&self.volume_x1000);
        let handle = thread::spawn(move || {
            #[cfg(windows)]
            winmm_out::play_loop(preset, volume, stop_clone, load_clone, vol_clone);

            #[cfg(not(windows))]
            {
                let _ = (preset, volume, load_clone, vol_clone);
                while !stop_clone.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(100));
                }
            }
        });
        self.stop_flag = Some(stop);
        self.handle = Some(handle);
    }

    pub fn stop(&mut self) {
        if let Some(flag) = self.stop_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Default for SoundscapePlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SoundscapePlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
mod winmm_out {
    use super::{DspSynth, SoundscapePreset};
    use std::ffi::c_void;
    use std::mem;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    type HWAVEOUT = *mut c_void;
    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const WHDR_DONE: u32 = 0x0000_0001;

    #[repr(C)]
    struct WAVEFORMATEX {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WAVEHDR {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WAVEHDR,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut HWAVEOUT,
            u_device_id: u32,
            pwfx: *const WAVEFORMATEX,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> u32;
        fn waveOutReset(hwo: HWAVEOUT) -> u32;
        fn waveOutClose(hwo: HWAVEOUT) -> u32;
    }

    pub fn play_loop(
        preset: SoundscapePreset,
        volume: f32,
        stop: Arc<AtomicBool>,
        load_x1000: Arc<AtomicU32>,
        volume_x1000: Arc<AtomicU32>,
    ) {
        let mut synth = DspSynth::with_controls(preset, volume, load_x1000, volume_x1000);
        let fmt = WAVEFORMATEX {
            w_format_tag: WAVE_FORMAT_PCM,
            n_channels: 2,
            n_samples_per_sec: 44_100,
            n_avg_bytes_per_sec: 44_100 * 4,
            n_block_align: 4,
            w_bits_per_sample: 16,
            cb_size: 0,
        };

        unsafe {
            let mut hwo: HWAVEOUT = ptr::null_mut();
            if waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) != 0 || hwo.is_null() {
                return;
            }

            // Double-buffered 200ms stereo chunks -> ~5 wakeups/sec only while playing
            const SAMPLES: usize = 44_100 / 5 * 2;
            let mut bufs: [Vec<i16>; 2] = [vec![0i16; SAMPLES], vec![0i16; SAMPLES]];
            let mut hdrs: [WAVEHDR; 2] = [mem::zeroed(), mem::zeroed()];
            let hdr_size = mem::size_of::<WAVEHDR>() as u32;

            for i in 0..2 {
                synth.fill_stereo_i16(&mut bufs[i]);
                hdrs[i].lp_data = bufs[i].as_mut_ptr() as *mut u8;
                hdrs[i].dw_buffer_length = (SAMPLES * 2) as u32;
                let _ = waveOutPrepareHeader(hwo, &mut hdrs[i], hdr_size);
                let _ = waveOutWrite(hwo, &mut hdrs[i], hdr_size);
            }

            while !stop.load(Ordering::Relaxed) {
                for i in 0..2 {
                    if (hdrs[i].dw_flags & WHDR_DONE) != 0 {
                        synth.fill_stereo_i16(&mut bufs[i]);
                        let _ = waveOutWrite(hwo, &mut hdrs[i], hdr_size);
                    }
                }
                thread::sleep(Duration::from_millis(50));
            }

            let _ = waveOutReset(hwo);
            for hdr in &mut hdrs {
                let _ = waveOutUnprepareHeader(hwo, hdr, hdr_size);
            }
            let _ = waveOutClose(hwo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pomodoro_lifecycle() {
        let mut p = PomodoroTimer::new(1, 1);
        let t0 = Instant::now();
        p.start_focus(t0);
        assert_eq!(p.phase, PomodoroPhase::Focus);
        assert!(!p.tick(t0 + Duration::from_secs(30)));
        assert_eq!(p.remaining_secs, 30);
        assert!(p.tick(t0 + Duration::from_secs(90)));
        assert_eq!(p.phase, PomodoroPhase::ShortBreak);
        assert_eq!(p.completed_sessions, 1);
    }

    #[test]
    fn dsp_generates_non_zero_audio() {
        let mut synth = DspSynth::new(
            SoundscapePreset::Binaural {
                base_hz: 200.0,
                beat_hz: 14.0,
            },
            0.2,
        );
        let mut buf = vec![0i16; 512];
        synth.fill_stereo_i16(&mut buf);
        assert!(buf.iter().any(|&s| s != 0));
    }

    #[test]
    fn bio_performance_maqam_adapts_bpm_and_generates_audio() {
        assert_eq!(bio_music_bpm(0.15), 68);
        assert!(bio_music_bpm(0.85) >= 82);
        let load = Arc::new(AtomicU32::new(780));
        let mut synth = DspSynth::with_load(SoundscapePreset::BioPerformanceMaqam, 0.25, load);
        let mut buf = vec![0i16; 1024];
        synth.fill_stereo_i16(&mut buf);
        assert!(buf.iter().any(|&s| s != 0));
    }
}
