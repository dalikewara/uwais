use reqwest::blocking::Client;
use serde::de::DeserializeOwned;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::Duration;

fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .user_agent("X-RUST-APP")
        .build()
        .map_err(|e| e.to_string())
}

pub fn fetch_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let res = client()?.get(url).send().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!(
            "HTTP {} while fetching {}",
            res.status().as_u16(),
            url
        ));
    }

    res.json::<T>().map_err(|e| e.to_string())
}

pub fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let mut res = client()?.get(url).send().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!(
            "HTTP {} while downloading {}",
            res.status().as_u16(),
            url
        ));
    }

    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    let mut file = File::create(dest).map_err(|e| e.to_string())?;

    io::copy(&mut res, &mut file).map_err(|e| e.to_string())?;

    Ok(())
}
