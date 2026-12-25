use colored::Colorize;
use std::io::{self, Write};

use crate::utils::print;

pub fn read(msg: &str) -> String {
    print!("{}", msg);

    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);

    input.trim().to_string()
}

pub fn read_confirm(msg: &str) -> bool {
    let answer = read(&format!("{} (y/{}) ", msg, "N".bright_white().bold()));

    print::plain("");

    answer.eq_ignore_ascii_case("y")
}
