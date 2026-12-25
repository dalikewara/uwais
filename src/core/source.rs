use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::utils::{exec, fs as ufs, http, os};

const RELEASE_API: &str = "https://api.github.com/repos/dalikewara/uwais/releases/latest";
const GITHUB_DOMAIN: &str = "github.com";
const DEFAULT_BRANCHES: &[&str] = &["master", "main"];
const TEMP_ARCHIVE_NAME: &str = ".uwais-repo.zip";

#[derive(Deserialize)]
struct Release {
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

pub fn fetch_project(input: &str) -> Result<(PathBuf, Option<PathBuf>), String> {
    let source = input.trim();
    let is_git = (source.starts_with("https://")
        || source.starts_with("http://")
        || source.starts_with("git@"))
        && source.ends_with(".git");

    if !is_git {
        let path = PathBuf::from(source);

        if path.is_dir() {
            return Ok((path, None));
        }

        return Err(format!("Invalid or missing source: {}", source));
    }

    let temp_dir = ufs::temp_dir("git");

    if try_github_zip(source, &temp_dir).is_err() {
        if !exec::exists(&ufs::cwd(), &["git"]) {
            ufs::remove_any(&temp_dir);
            return Err("Git is not installed or not in PATH".into());
        }

        let dir_str = temp_dir.to_string_lossy().into_owned();
        let clone_args = ["git".into(), "clone".into(), source.into(), dir_str];

        if let Err(e) = exec::run(&ufs::cwd(), &clone_args) {
            ufs::remove_any(&temp_dir);
            return Err(format!("Failed to clone {}: {}", source, e));
        }
    }

    if !temp_dir.is_dir() {
        return Err("Failed to download Git source".into());
    }

    Ok((unwrap_single_subdir(&temp_dir), Some(temp_dir)))
}

pub fn download_latest_binary(exe_name: &str) -> Result<(PathBuf, PathBuf), String> {
    let suffix = os::release_zip_suffix().ok_or("Unsupported operating system")?;
    let release: Release = http::fetch_json(RELEASE_API)?;

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name.ends_with(suffix))
        .ok_or("No matching release asset found for the current OS")?;

    let temp_dir = ufs::temp_dir("release");
    let zip_path = temp_dir.join(&asset.name);

    if let Err(e) = http::download_file(&asset.browser_download_url, &zip_path) {
        ufs::remove_any(&temp_dir);
        return Err(e);
    }

    if let Err(e) = ufs::unzip(&zip_path, &temp_dir) {
        ufs::remove_any(&temp_dir);
        return Err(e);
    }

    let binary_path = temp_dir.join(exe_name);

    if !binary_path.is_file() {
        ufs::remove_any(&temp_dir);
        return Err(format!(
            "Binary not found after extraction: {}",
            binary_path.display()
        ));
    }

    Ok((binary_path, temp_dir))
}

fn try_github_zip(url: &str, dest: &Path) -> Result<(), String> {
    if !url.contains(GITHUB_DOMAIN) {
        return Err("Not a GitHub URL".into());
    }

    let base_url = url.trim_end_matches('/').trim_end_matches(".git");
    let zip_path = dest.join(TEMP_ARCHIVE_NAME);

    for branch in DEFAULT_BRANCHES {
        let zip_url = format!("{}/archive/refs/heads/{}.zip", base_url, branch);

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
        .map(|entry| entry.path())
        .collect();

    if entries.len() == 1 && entries[0].is_dir() {
        entries[0].clone()
    } else {
        dir.to_path_buf()
    }
}
