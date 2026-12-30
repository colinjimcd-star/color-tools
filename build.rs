use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");
    println!("cargo:rerun-if-changed=assets/windows.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }
    let Some(windres) = find_windres() else {
        println!("cargo:warning=windres not found; exe file icon will be skipped");
        return;
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icon.res");
    let status = Command::new(&windres)
        .args([
            "-O",
            "coff",
            "-o",
            out.to_str().expect("out path"),
            "assets/windows.rc",
        ])
        .status()
        .expect("run windres");
    if !status.success() {
        println!("cargo:warning=windres failed; exe file icon will be skipped");
        return;
    }
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn find_windres() -> Option<PathBuf> {
    let names = [
        "x86_64-w64-mingw32-windres.exe",
        "llvm-windres.exe",
        "windres.exe",
        "x86_64-w64-mingw32-windres",
        "llvm-windres",
        "windres",
    ];
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for name in names {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    find_in_dir(
        &local.join("Microsoft/WinGet/Packages"),
        "x86_64-w64-mingw32-windres.exe",
        8,
    )
}

fn find_in_dir(dir: &Path, name: &str, depth: u8) -> Option<PathBuf> {
    if depth == 0 || !dir.is_dir() {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().is_some_and(|n| n == name) {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_in_dir(&path, name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}
