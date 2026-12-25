use std::process::exit;

use crate::utils::print;

pub fn run() {
    print::err("The command is invalid", "");
    exit(1);
}
