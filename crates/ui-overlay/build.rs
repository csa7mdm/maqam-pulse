use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        versions.sort();
        return versions.pop();
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=../../assets/zen-pulse.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico_path = Path::new("../../assets/zen-pulse.ico")
        .canonicalize()
        .ok();
    let (Some(rc_exe), Some(ico)) = (find_rc_exe(), ico_path) else {
        return;
    };
    let clean_ico = ico
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "/");
    let rc_file = out_dir.join("zen_pulse.rc");
    let res_file = out_dir.join("zen_pulse.res");
    let _ = fs::write(&rc_file, format!("1 ICON \"{clean_ico}\"\n"));

    let status = Command::new(rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status();
    if status.is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bins={}", res_file.display());
    }
}
