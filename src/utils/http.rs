use reqwest::blocking::Client;
use serde::de::DeserializeOwned;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::Duration;

const HTTP_TIMEOUT_SECS: u64 = 30;
const HTTP_CONNECT_TIMEOUT_SECS: u64 = 10;
const HTTP_USER_AGENT: &str = "X-RUST-APP";

fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
        .connect_timeout(Duration::from_secs(HTTP_CONNECT_TIMEOUT_SECS))
        .user_agent(HTTP_USER_AGENT)
        .build()
        .map_err(|e| e.to_string())
}

pub fn fetch_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let response = client()?.get(url).send().map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!(
            "HTTP {} while fetching {}",
            response.status().as_u16(),
            url
        ));
    }

    response.json::<T>().map_err(|e| e.to_string())
}

pub fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let mut response = client()?.get(url).send().map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!(
            "HTTP {} while downloading {}",
            response.status().as_u16(),
            url
        ));
    }

    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    let mut file = File::create(dest).map_err(|e| e.to_string())?;
    io::copy(&mut response, &mut file).map_err(|e| e.to_string())?;

    Ok(())
}
