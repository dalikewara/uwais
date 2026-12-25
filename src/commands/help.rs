use colored::Colorize;
use std::path::MAIN_SEPARATOR_STR;

use crate::utils::{print, version};

pub fn run() {
    let sep = MAIN_SEPARATOR_STR;
    let dash = "-".bright_yellow();

    print::plain(&format!(
        "\nWelcome to {}—formerly named AyaPingPing, a project structure generator to build \
         applications that follow Clean Architecture and Feature-Driven Design concept in various \
         programming languages (such as Golang, Python, Typescript, etc.). It aims to be a seamless \
         and very simple project structure while avoiding unnecessary complexity.\n\n",
        format!("Uwais (v{})", version::APP_VERSION).bright_white().bold()
    ));

    print::plain("Command:");
    row(
        &"version".bright_cyan().to_string(),
        7,
        "Get the current uwais version",
    );
    row(
        &"update".bright_cyan().to_string(),
        6,
        "Update to the latest uwais version",
    );

    for (cmd, desc) in [
        ("go", "Generate new Golang project"),
        ("py", "Generate new Python project"),
        ("ts", "Generate new TypeScript project"),
        ("node", "Generate new NodeJS project"),
        ("rs", "Generate new Rust project"),
    ] {
        row(
            &format!("{} {}", cmd.bright_cyan(), "[VERSION]".bright_black()),
            cmd.len() + 10,
            desc,
        );
    }

    row(
        &format!("{} {}", "import".bright_cyan(), "OPTION".bright_purple()),
        13,
        "Command to import function(s) from a source project",
    );
    for (opt, desc) in [
        ("common", "Import common function(s)"),
        ("domain", "Import domain(s)"),
        ("feature", "Import feature(s)"),
    ] {
        row(
            &format!(
                "    {} NAMES... {} {}",
                opt.bright_purple(),
                "SOURCE".bright_blue(),
                "[VERSION]".bright_black()
            ),
            opt.len() + 30,
            desc,
        );
    }

    row(
        &format!("{} {}", "add".bright_cyan(), "OPTION".bright_purple()),
        10,
        "Command to add template(s) to the current project",
    );
    for (opt, desc) in [
        ("common", "Add new common function(s) template"),
        ("domain", "Add new domain(s) template"),
        ("feature", "Add new feature(s) template"),
    ] {
        row(
            &format!(
                "    {} NAMES... {}",
                opt.bright_purple(),
                "[VERSION]".bright_black()
            ),
            opt.len() + 23,
            desc,
        );
    }

    print::plain(&format!("\n\n{}", "Note:".bright_yellow()));
    print::plain(&format!("{} {} is OPTIONAL", dash, "[ ]".bright_black()));
    print::plain(&format!(
        "{} ... represents multiple values separated by commas (no spaces allowed)",
        dash
    ));
    print::plain(&format!(
        "{} VERSION is the structure version. Available versions (default is {}):",
        dash,
        version::STRUCTURE_VERSION
    ));
    for structure_version in version::AVAILABLE_STRUCTURE_VERSIONS {
        print::plain(&format!("  {} {}", dash, structure_version));
    }
    print::plain(&format!(
        "{} A {} project can be one of these:",
        dash,
        "SOURCE".bright_blue()
    ));
    print::plain(&format!(
        "  {} {}",
        dash,
        format!("{sep}the{sep}project{sep}full{sep}path").bright_blue()
    ));
    print::plain(&format!(
        "  {} {}",
        dash,
        "git@github.com:username/your/project.git".bright_blue()
    ));
    print::plain(&format!(
        "  {} {}",
        dash,
        "https://github.com/username/your/project.git".bright_blue()
    ));

    print::plain(&format!("\n\n{}", "Usage:".bright_green()));
    print::plain(&format!(
        "Generate a new Golang project:\n\n    {} {}",
        "uwais".bright_cyan(),
        "go".bright_cyan()
    ));
    print::plain(&format!(
        "\nImport features from another project:\n\n    {} {} {} user,product {}",
        "uwais".bright_cyan(),
        "import".bright_cyan(),
        "feature".bright_purple(),
        format!("{sep}my{sep}project{sep}path").bright_blue()
    ));
    print::plain(&format!(
        "\nImport common functions from another project:\n\n    {} {} {} validator,formatter {}\n",
        "uwais".bright_cyan(),
        "import".bright_cyan(),
        "common".bright_purple(),
        "git@github.com:username/my/project.git".bright_blue()
    ));
}

fn row(left: &str, visible_len: usize, desc: &str) {
    let pad = 42usize.saturating_sub(visible_len);
    print::plain(&format!("{left}{:pad$}{desc}", ""));
}
