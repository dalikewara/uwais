mod commands;
mod core;
mod utils;

use std::process::exit;

use crate::core::cli::Command;
use crate::utils::{os, print};

fn main() {
    print::init();

    if !os::is_supported() {
        print::err("The current OS is not supported", "");
        exit(1);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();

    match Command::parse(&args) {
        Command::Help => commands::help::run(),
        Command::Version => commands::version::run(),
        Command::Update => commands::update::run(),
        Command::UpdaterTask => commands::update::run_updater_task(),
        Command::UpdaterTaskClearance => commands::update::run_updater_clearance(),
        Command::Generate { lang, version } => commands::generate::run(lang, version.as_deref()),
        Command::Add {
            part,
            names,
            version,
        } => commands::add::run(&part, &names, version.as_deref()),
        Command::Import {
            part,
            names,
            source,
            version,
        } => commands::import::run(&part, &names, &source, version.as_deref()),
        Command::Unknown => commands::unknown::run(),
    }
}
