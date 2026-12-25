use std::fs;
use std::process::exit;
use std::thread;
use std::time::Duration;

use crate::core::source;
use crate::utils::{exec, fs as ufs, os, print};

const UPDATER_PREFIX: &str = "latest-";
const RETRY_DELAY_MS: u64 = 100;
const CLEARANCE_MAX_RETRIES: u8 = 20;
const INSTALLER_URL: &str = "https://github.com/dalikewara/uwais/releases/latest";
const INSTALL_SCRIPT_URL: &str =
    "https://raw.githubusercontent.com/dalikewara/uwais/master/install.sh";

pub fn run() {
    let (_, exe_name, exe_dir) = os::current_exe();

    print::info("Checking latest Uwais source");
    print::info("Getting the latest update");

    let (binary_path, temp_dir) = match source::download_latest_binary(&exe_name) {
        Ok(result) => result,
        Err(e) => {
            print::err("Getting the latest update", &e);
            exit(1);
        }
    };

    print::info("Updating Uwais");

    let updater_path = exe_dir.join(format!("{}{}", UPDATER_PREFIX, exe_name));

    if let Err(e) = fs::copy(&binary_path, &updater_path) {
        print_copy_error(&e.to_string());
        ufs::remove_any(&temp_dir);
        exit(1);
    }

    let _ = exec::spawn(
        &ufs::cwd(),
        &[&updater_path.to_string_lossy(), "--updater-task"],
    );

    print::done("Updating Uwais");
    ufs::remove_any(&temp_dir);
}

pub fn run_updater_task() {
    let (exe_path, exe_name, exe_dir) = os::current_exe();

    let Some(target_name) = exe_name.strip_prefix(UPDATER_PREFIX) else {
        return;
    };

    let target_path = exe_dir.join(target_name);

    loop {
        if fs::copy(&exe_path, &target_path).is_ok() {
            let _ = exec::spawn(
                &ufs::cwd(),
                &[&target_path.to_string_lossy(), "--updater-task-clearance"],
            );
            break;
        }

        thread::sleep(Duration::from_millis(RETRY_DELAY_MS));
    }
}

pub fn run_updater_clearance() {
    let (_, exe_name, exe_dir) = os::current_exe();

    if exe_name.starts_with(UPDATER_PREFIX) {
        return;
    }

    let updater_path = exe_dir.join(format!("{}{}", UPDATER_PREFIX, exe_name));

    for _ in 0..CLEARANCE_MAX_RETRIES {
        if !updater_path.is_file() || fs::remove_file(&updater_path).is_ok() {
            return;
        }

        thread::sleep(Duration::from_millis(RETRY_DELAY_MS));
    }
}

fn print_copy_error(msg: &str) {
    let is_perm = msg.contains("os error 5")
        || msg.contains("Access is denied")
        || msg.contains("Permission denied")
        || msg.contains("os error 13");

    if !is_perm {
        print::err("Updating Uwais", msg);
        return;
    }

    if os::is_windows() {
        print::err("Access denied - Administrator privileges required", "");
        print::warn("Please run this command as Administrator", "");

        println!("\n  1. Open Command Prompt or PowerShell as Administrator");
        println!("  2. Run: uwais update\n");
        println!("Alternatively, download the latest installer from:");
        println!("  {}", INSTALLER_URL);
    } else {
        print::err("Permission denied - Elevated privileges required", "");
        print::warn("Please run this command with sudo", "");

        println!("\n  sudo uwais update\n");
        println!("Or reinstall using:");
        println!("  curl -sSL {} | sh", INSTALL_SCRIPT_URL);
    }
}
