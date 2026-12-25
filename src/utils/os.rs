use std::path::PathBuf;

use crate::utils::fs;

pub const fn is_windows() -> bool {
    cfg!(target_os = "windows")
}

pub const fn is_linux() -> bool {
    cfg!(target_os = "linux")
}

pub const fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

pub const fn is_supported() -> bool {
    is_windows() || is_linux() || is_macos()
}

pub const fn release_zip_suffix() -> Option<&'static str> {
    if is_windows() {
        Some("windows.zip")
    } else if is_linux() {
        Some("linux.zip")
    } else if is_macos() {
        Some("macos.zip")
    } else {
        None
    }
}

pub fn current_exe() -> (PathBuf, String, PathBuf) {
    let path = std::env::current_exe().unwrap_or_default();
    let name = fs::dir_name(&path);
    let dir = path.parent().map(PathBuf::from).unwrap_or_default();

    (path, name, dir)
}
