use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::lang::Lang;
use crate::core::{template, toolchain};
use crate::utils::{exec, fs as ufs, input, print, version};

const SETUP_HINT: &str = "This may cause the project not configures well and not working";
const RUST_DEPS: &[&str] = &[
    "chrono",
    "once_cell",
    "actix_web",
    "serde --features derive",
    "serde_json",
    "async_trait",
];

pub fn run(lang: Lang, version_arg: Option<&str>) {
    let Some(ver) = version::resolve_structure_version(version_arg) else {
        print::err("The structure version is invalid", "");
        return;
    };

    let Some(template_dir) = template::embedded_dir(ver, lang) else {
        print::err("Structure template not found", "");
        return;
    };

    println!();

    let project_name = ask_project_name();
    let project_dir = PathBuf::from(&project_name);

    let mut module_name = String::new();
    let mut is_vendoring = false;
    let mut custom_py: Option<String> = None;

    match lang {
        Lang::Go => {
            module_name = ask_non_empty(
                "Enter Go module name (ex: github.com/user/project): ",
                "Go module",
            );
            is_vendoring = !ask_disable("We use vendoring by default");
        }

        Lang::Python => {
            is_vendoring = !ask_disable("We use virtual environment (venv) by default");

            let default_py = toolchain::python_cmd(&project_dir, false, None);
            let ans = input::read(&format!(
                "\nBy default, we use '{}' for setup. Type '{}' and press {} to use another Python command: ",
                default_py.bright_white(),
                "y".bright_white().bold(),
                "Enter".bright_white().bold()
            ));

            if ans.eq_ignore_ascii_case("y") {
                custom_py = Some(ask_python_cmd(&project_dir));
            }
        }

        _ => {}
    }

    let py_cmd = toolchain::python_cmd(&project_dir, false, custom_py.as_deref());

    print_summary(
        lang,
        ver,
        &project_name,
        &module_name,
        is_vendoring,
        &py_cmd,
    );

    if !input::read_confirm("Do you want to continue?") {
        print::done("Aborted");
        return;
    }

    print::info("Generating");

    if project_dir.exists() {
        print::err(
            "Generating",
            &format!(
                "The directory `{}` already exists",
                print::colored_path(&project_dir)
            ),
        );
        return;
    }

    let vendoring_script = match lang {
        Lang::Go if is_vendoring => "go mod vendor".to_string(),
        Lang::Python if is_vendoring => format!("{} -m venv venv", py_cmd),
        _ => String::new(),
    };

    if let Err(e) = copy_templates(
        template_dir,
        &project_dir,
        ver,
        lang,
        &project_name,
        &module_name,
        &vendoring_script,
    ) {
        print::err("Generating", &e);
        ufs::remove_any(&project_dir);
        return;
    }

    setup_project(
        lang,
        &project_dir,
        &module_name,
        is_vendoring,
        custom_py.as_deref(),
    );

    let run_hint = toolchain::run_hint(lang, &project_dir, is_vendoring, custom_py.as_deref());
    print_success(&project_name, &run_hint);

    print::done("Generating");
}

fn copy_templates(
    template_dir: &include_dir::Dir,
    project_dir: &Path,
    ver: &str,
    lang: Lang,
    project_name: &str,
    module_name: &str,
    vendoring_script: &str,
) -> Result<(), String> {
    fs::create_dir_all(project_dir).map_err(|e| e.to_string())?;
    print::done(&format!(
        "Create dir `{}`",
        print::colored_path(project_dir)
    ));

    for entry in template::walk_entries(template_dir) {
        if entry
            .path()
            .to_string_lossy()
            .contains(template::TEMPLATE_TOKEN)
        {
            continue;
        }

        let rel = entry
            .path()
            .strip_prefix(template_dir.path())
            .map_err(|e| e.to_string())?;

        let target: PathBuf = std::iter::once(project_dir.as_os_str().to_os_string())
            .chain(rel.components().map(|c| {
                let s = c.as_os_str().to_string_lossy();
                s.strip_suffix(template::STRIP_EXT).unwrap_or(&s).into()
            }))
            .collect();

        if entry.as_dir().is_some() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            print::done(&format!("Create dir `{}`", print::colored_path(&target)));
        } else if let Some(file) = entry.as_file() {
            let raw = file.contents_utf8().ok_or("Invalid UTF-8 template file")?;
            let content = template::render(
                raw,
                ver,
                lang,
                project_name,
                module_name,
                vendoring_script,
                None,
            );

            ufs::create_file(&target, &content)?;
            print::done(&format!("Create file `{}`", print::colored_path(&target)));
        }
    }

    Ok(())
}

fn setup_project(
    lang: Lang,
    dir: &Path,
    module_name: &str,
    is_vendoring: bool,
    custom_py: Option<&str>,
) {
    match lang {
        Lang::Go => {
            let mut cmds = vec![
                vec!["go".into(), "mod".into(), "init".into(), module_name.into()],
                vec!["go".into(), "mod".into(), "tidy".into()],
            ];

            if is_vendoring {
                cmds.push(vec!["go".into(), "mod".into(), "vendor".into()]);
            }

            exec::run_all(dir, &cmds, SETUP_HINT);
        }

        Lang::Python => {
            if is_vendoring {
                let py = toolchain::python_cmd(dir, false, custom_py);

                if !py.is_empty() {
                    exec::run_all(
                        dir,
                        &[vec![py, "-m".into(), "venv".into(), "venv".into()]],
                        SETUP_HINT,
                    );
                }
            }

            let pip = toolchain::pkg_manager(lang, dir, is_vendoring);

            if !pip.is_empty() {
                let cmds = vec![
                    vec![
                        pip.clone(),
                        "install".into(),
                        "-r".into(),
                        "requirements.txt".into(),
                    ],
                    vec![pip, "freeze".into(), ">".into(), "requirements.txt".into()],
                ];

                exec::run_all(dir, &cmds, SETUP_HINT);
            }
        }

        Lang::TypeScript => {
            let npm = toolchain::pkg_manager(lang, dir, false);

            if !npm.is_empty() {
                exec::run_all(dir, &[vec![npm, "install".into()]], SETUP_HINT);
            }

            let build_cmds: Vec<Vec<String>> = ["tsc", "tsc-alias"]
                .iter()
                .filter_map(|t| toolchain::find_node_tool(dir, t))
                .collect();

            exec::run_all(dir, &build_cmds, SETUP_HINT);
        }

        Lang::NodeJS => {
            let npm = toolchain::pkg_manager(lang, dir, false);

            if !npm.is_empty() {
                exec::run_all(dir, &[vec![npm, "install".into()]], SETUP_HINT);
            }
        }

        Lang::Rust => {
            let mut cmds = vec![vec!["cargo".into(), "init".into()]];

            for pkg in RUST_DEPS {
                cmds.extend(toolchain::install_pkg_cmds(lang, dir, pkg));
            }

            exec::run_all(dir, &cmds, SETUP_HINT);
        }
    }
}

fn ask_project_name() -> String {
    let mut msg = "Enter project name (ex: myproject): ";

    loop {
        let name = input::read(msg);

        if name.is_empty() {
            msg = "Project name cannot be empty. Enter another name: ";
        } else if name.contains(' ') {
            msg = "Project name cannot contain space. Enter another name: ";
        } else if Path::new(&name).exists() {
            msg = "Project already exists. Enter another name: ";
        } else {
            return name;
        }
    }
}

fn ask_non_empty(initial: &str, label: &str) -> String {
    let mut msg = initial.to_string();

    loop {
        let val = input::read(&msg);

        if !val.is_empty() {
            return val;
        }

        msg = format!("{} cannot be empty. Enter another name: ", label);
    }
}

fn ask_disable(msg: &str) -> bool {
    let ans = input::read(&format!(
        "{}, Type '{}' and press {} if you don't want to use it: ",
        msg,
        "n".bright_white().bold(),
        "Enter".bright_white().bold()
    ));

    ans.eq_ignore_ascii_case("n")
}

fn ask_python_cmd(dir: &Path) -> String {
    let mut msg = "Enter Python command you want to use: ".to_string();

    loop {
        let cmd = input::read(&msg);

        if cmd.is_empty() {
            msg = "Python command cannot be empty. Enter a valid command: ".into();
        } else if !toolchain::VALID_PYTHON_CMDS.contains(&cmd.as_str()) {
            msg = format!(
                "`{}` is not a recognized Python command. Enter a valid command: ",
                cmd.bright_red()
            );
        } else if !exec::exists(dir, &[&cmd]) {
            msg = format!(
                "`{}` does not exist on this system. Enter an existing one: ",
                cmd.bright_red()
            );
        } else {
            return cmd;
        }
    }
}

fn print_summary(
    lang: Lang,
    ver: &str,
    project: &str,
    module: &str,
    vendoring: bool,
    py_cmd: &str,
) {
    println!("\n");
    print::info("Project Summary");

    println!(
        "\nLanguage: {}",
        lang.display_name().bright_magenta().bold()
    );
    println!("Structure version: {}", ver.bright_yellow().bold());
    println!("Project name: {}", project);

    if lang == Lang::Go {
        println!("Go module: {}", module);
        println!("Vendoring: {}", if vendoring { "yes" } else { "no" });
    } else if lang == Lang::Python {
        println!(
            "Virtual environment (venv): {}",
            if vendoring { "yes" } else { "no" }
        );
        println!("Python command: {}", py_cmd.bright_cyan());
    }

    println!("\n");
}

fn print_success(project: &str, run_cmd: &str) {
    println!();
    print::info("Project Generated");

    println!("\nTo get started, you can enter to your project directory:\n");
    println!("    {} {}", "cd".bright_cyan(), project.bright_cyan());

    println!("\nthen, run your application (for example):\n");
    println!("    {}", run_cmd.bright_cyan());

    println!("\nOnce the application is running, it will be available at:\n");
    println!("    {}", "http://localhost:8080".bright_blue());

    println!("\nFor example, you can try:\n");
    println!(
        "    {} {}\n",
        "curl".bright_cyan(),
        "http://localhost:8080/todos".bright_blue()
    );
}
