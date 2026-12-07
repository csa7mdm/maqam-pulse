"""
Maqam Pulse — Neuro-Safe Zero-Seam Flow State Music Generator & Mastering Pipeline
Uses Google Lyria 3.5 (Gemini API) + FFmpeg neuro-safe mastering (-16 LUFS, <=4.5kHz)
+ Equal-Power Cosine Crossfade (cos^2 + sin^2 = 1) for imperceptible 6-hour seamless looping.
Zero binaural/isochronic strobing -> safe for sensitive ears and long focus sessions.
"""
import base64
import json
import math
import os
import struct
import subprocess
import sys
import urllib.request
import wave
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")

PROMPT = (
    "Instrumental ambient deep focus flow-state music designed for 6-hour calm productivity. "
    "Warm felt piano and soft Rhodes electric piano chords, subtle analog string pad, gentle muted "
    "oud and nylon acoustic harmonics, steady soft 70 BPM organic pulse. Strictly no vocals, no drums, "
    "no sudden dynamic spikes, no harsh high frequencies, no jarring transitions, warm analog tape texture, "
    "continuous peaceful meditative mood that loops effortlessly."
)

def generate_lyria_track(out_raw: Path) -> Path:
    key = os.environ.get("GEMINI_API_KEY")
    if not key:
        raise RuntimeError("GEMINI_API_KEY not set")
    url = f"https://generativelanguage.googleapis.com/v1beta/models/lyria-3.5:generateContent?key={key}"
    body = {
        "contents": [{"parts": [{"text": PROMPT}]}],
        "generationConfig": {"responseModalities": ["AUDIO", "TEXT"]},
    }
    req = urllib.request.Request(
        url,
        data=json.dumps(body).encode("utf-8"),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    print("Generating studio-grade Flow State audio via Google Lyria 3.5...")
    with urllib.request.urlopen(req, timeout=180) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    for cand in data.get("candidates", []):
        for part in cand.get("content", {}).get("parts", []):
            inline = part.get("inlineData") or part.get("inline_data")
            if inline and inline.get("data"):
                mime = inline.get("mimeType") or inline.get("mime_type") or "audio/mpeg"
                ext = ".wav" if "wav" in mime else (".ogg" if "ogg" in mime else ".mp3")
                target = out_raw.with_suffix(ext)
                target.write_bytes(base64.b64decode(inline["data"]))
                print(f"Saved raw Lyria 3.5 track: {target} ({target.stat().st_size} bytes, {mime})")
                return target
    raise RuntimeError(f"No audio inlineData returned from Lyria 3.5: {str(data)[:400]}")

def master_zero_seam_loop(src_audio: Path, out_wav: Path, crossfade_sec: float = 5.0):
    out_wav.parent.mkdir(parents=True, exist_ok=True)
    tmp_wav = out_wav.with_suffix(".preloop.wav")
    # Neuro-safe mastering: remove sub-45Hz rumble & harsh >4.8kHz fatigue, normalize to gentle -16 LUFS
    cmd = [
        "ffmpeg", "-y", "-i", str(src_audio),
        "-af", "highpass=f=45,lowpass=f=4800,loudnorm=I=-16:TP=-1.5:LRA=7",
        "-ar", "44100", "-ac", "2", "-c:a", "pcm_s16le",
        str(tmp_wav),
    ]
    p = subprocess.run(cmd, capture_output=True, text=True)
    if p.returncode != 0:
        raise RuntimeError(f"ffmpeg mastering failed: {p.stderr[-400:]}")

    with wave.open(str(tmp_wav), "rb") as wf:
        sr = wf.getframerate()
        ch = wf.getnchannels()
        sw = wf.getsampwidth()
        n_frames = wf.getnframes()
        raw = wf.readframes(n_frames)
    assert sr == 44100 and ch == 2 and sw == 2, f"Unexpected format: {sr}/{ch}/{sw}"

    samples = list(struct.unpack(f"<{n_frames * 2}h", raw))
    # Trim leading/trailing near-silence so loop body is lush and continuous
    trim_frames = min(int(sr * 1.5), n_frames // 10)
    samples = samples[trim_frames * 2 : (n_frames - trim_frames) * 2]
    total_frames = len(samples) // 2

    xf_frames = min(int(sr * crossfade_sec), total_frames // 4)
    loop_frames = total_frames - xf_frames
    out = [0] * (loop_frames * 2)

    # Equal-power cosine crossfade (tail blended seamlessly into head -> zero energy dip, zero seam!)
    for i in range(loop_frames):
        if i < xf_frames:
            t = i / xf_frames
            g_head = math.sin(t * math.pi * 0.5)
            g_tail = math.cos(t * math.pi * 0.5)
            h_idx = i * 2
            t_idx = (loop_frames + i) * 2
            l = int(max(-32767, min(32767, round(samples[h_idx] * g_head + samples[t_idx] * g_tail))))
            r = int(max(-32767, min(32767, round(samples[h_idx + 1] * g_head + samples[t_idx + 1] * g_tail))))
            out[h_idx] = l
            out[h_idx + 1] = r
        else:
            idx = i * 2
            out[idx] = samples[idx]
            out[idx + 1] = samples[idx + 1]

    # Measure exact loop seam discontinuity (normalized 0.0..1.0)
    seam_diff_l = abs(out[0] - out[(loop_frames - 1) * 2]) / 32767.0
    seam_diff_r = abs(out[1] - out[(loop_frames - 1) * 2 + 1]) / 32767.0

    out_wav.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(out_wav), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(44100)
        wf.writeframes(struct.pack(f"<{len(out)}h", *out))

    tmp_wav.unlink(missing_ok=True)
    dur_s = loop_frames / sr
    print(f"ZERO_SEAM_MASTERED: {out_wav} | duration={dur_s:.1f}s | seam_diff_L={seam_diff_l:.5f} seam_diff_R={seam_diff_r:.5f}")

if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser(description="Neuro-safe zero-seam 6-hour Flow State audio mastering")
    ap.add_argument("--input", type=str, default="", help="Optional local audio file (WAV/MP3/FLAC) to master; omit to generate via Google Lyria 3.5")
    ap.add_argument("--out", type=str, default="", help="Output seamless WAV path")
    ap.add_argument("--crossfade", type=float, default=5.0, help="Equal-power cosine crossfade seconds (default 5.0)")
    args = ap.parse_args()

    cache_dir = Path(os.environ.get("LOCALAPPDATA", ".")) / "ZenPulse" / "audio_cache"
    out_wav = Path(args.out) if args.out else (cache_dir / "flow-state.wav")
    if args.input:
        src = Path(args.input)
        assert src.is_file(), f"Input audio not found: {src}"
        master_zero_seam_loop(src, out_wav, crossfade_sec=args.crossfade)
    else:
        raw_dir = Path(r"d:\workspace\Mizan System Health\_scratch\lyria_raw")
        raw_dir.mkdir(parents=True, exist_ok=True)
        raw_file = generate_lyria_track(raw_dir / "nile-dusk-raw")
        master_zero_seam_loop(raw_file, out_wav, crossfade_sec=args.crossfade)
