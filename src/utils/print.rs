use colored::{ColoredString, Colorize};
use std::path::Path;

pub fn init() {
    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);
}

pub fn info(msg: &str) {
    println!("{} {}...", "=>".bright_cyan(), msg);
}

pub fn done(msg: &str) {
    println!(
        "{} {}. {}",
        "=>".bright_cyan(),
        msg,
        "[DONE]".bright_green().bold()
    );
}

pub fn warn(msg: &str, detail: &str) {
    println!(
        "{} {}... {} !! {}.",
        "=>".bright_yellow(),
        msg.bright_yellow(),
        "[WARN]".bright_yellow().bold(),
        detail.yellow().bold()
    );
}

pub fn err(msg: &str, detail: &str) {
    println!(
        "{} {}... {} !! {}.",
        "=>".bright_red(),
        msg.bright_red(),
        "[ERR]".bright_red().bold(),
        detail.red().bold()
    );
}

pub fn colored_path<P: AsRef<Path>>(path: P) -> ColoredString {
    path.as_ref().to_string_lossy().bright_blue()
}

pub fn plain(msg: &str) {
    println!("{}", msg);
}
