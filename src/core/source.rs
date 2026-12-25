use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::utils::{exec, fs as ufs, http, os};

const RELEASE_API: &str = "https://api.github.com/repos/dalikewara/uwais/releases/latest";

#[derive(Deserialize)]
struct Release {
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

/// Fetches an import source (local directory or Git repository).
/// Returns `(project_dir, optional_temp_dir_to_clean)`.
pub fn fetch_project(input: &str) -> Result<(PathBuf, Option<PathBuf>), String> {
    let src = input.trim();
    let is_git =
        (src.starts_with("https://") || src.starts_with("http://") || src.starts_with("git@"))
            && src.ends_with(".git");

    if !is_git {
        let path = PathBuf::from(src);

        if path.is_dir() {
            return Ok((path, None));
        }

        return Err(format!("Invalid or missing source: {}", src));
    }

    let tmp = ufs::temp_dir("git");

    if try_github_zip(src, &tmp).is_err() {
        if !exec::exists(&ufs::cwd(), &["git"]) {
            ufs::remove_any(&tmp);
            return Err("Git is not installed or not in PATH".into());
        }

        let dir_str = tmp.to_string_lossy().into_owned();
        let clone_args = ["git".into(), "clone".into(), src.into(), dir_str];

        if let Err(e) = exec::run(&ufs::cwd(), &clone_args) {
            ufs::remove_any(&tmp);
            return Err(format!("Failed to clone {}: {}", src, e));
        }
    }

    if !tmp.is_dir() {
        return Err("Failed to download Git source".into());
    }

    Ok((unwrap_single_subdir(&tmp), Some(tmp)))
}

/// Downloads and extracts the latest Uwais binary matching the current OS.
/// Returns `(binary_path, temp_dir_to_clean)`.
pub fn download_latest_binary(exe_name: &str) -> Result<(PathBuf, PathBuf), String> {
    let suffix = os::release_zip_suffix().ok_or("Unsupported operating system")?;
    let release: Release = http::fetch_json(RELEASE_API)?;

    let asset = release
        .assets
        .iter()
        .find(|a| a.name.ends_with(suffix))
        .ok_or("No matching release asset found for the current OS")?;

    let tmp = ufs::temp_dir("release");
    let zip_path = tmp.join(&asset.name);

    if let Err(e) = http::download_file(&asset.browser_download_url, &zip_path) {
        ufs::remove_any(&tmp);
        return Err(e);
    }

    if let Err(e) = ufs::unzip(&zip_path, &tmp) {
        ufs::remove_any(&tmp);
        return Err(e);
    }

    let bin = tmp.join(exe_name);

    if !bin.is_file() {
        ufs::remove_any(&tmp);
        return Err(format!(
            "Binary not found after extraction: {}",
            bin.display()
        ));
    }

    Ok((bin, tmp))
}

fn try_github_zip(url: &str, dest: &Path) -> Result<(), String> {
    if !url.contains("github.com") {
        return Err("Not a GitHub URL".into());
    }

    let base = url.trim_end_matches('/').trim_end_matches(".git");
    let zip_path = dest.join(".uwais-repo.zip");

    for branch in ["master", "main"] {
        let zip_url = format!("{}/archive/refs/heads/{}.zip", base, branch);

        if http::download_file(&zip_url, &zip_path).is_ok() {
            let extracted = ufs::unzip(&zip_path, dest);
            let _ = fs::remove_file(&zip_path);

            if extracted.is_ok() {
                return Ok(());
            }
        }
    }

    Err("Failed to download GitHub archive".into())
}

fn unwrap_single_subdir(dir: &Path) -> PathBuf {
    let entries: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();

    if entries.len() == 1 && entries[0].is_dir() {
        entries[0].clone()
    } else {
        dir.to_path_buf()
    }
}
