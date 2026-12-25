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
    let Some(structure_version) = version::resolve_structure_version(version_arg) else {
        print::err("The structure version is invalid", "");
        return;
    };

    let Some(template_dir) = template::embedded_dir(structure_version, lang) else {
        print::err("Structure template not found", "");
        return;
    };

    print::plain("");

    let project_name = ask_project_name();
    let project_dir = PathBuf::from(&project_name);

    let mut module_name = String::new();
    let mut is_vendoring = false;
    let mut custom_python: Option<String> = None;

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

            let default_python = toolchain::python_cmd(&project_dir, false, None);
            let answer = input::read(&format!(
                "\nBy default, we use '{}' for setup. Type '{}' and press {} to use another Python command: ",
                default_python.bright_white(),
                "y".bright_white().bold(),
                "Enter".bright_white().bold()
            ));

            if answer.eq_ignore_ascii_case("y") {
                custom_python = Some(ask_python_cmd(&project_dir));
            }
        }

        _ => {}
    }

    let python_cmd = toolchain::python_cmd(&project_dir, false, custom_python.as_deref());

    print_summary(
        lang,
        structure_version,
        &project_name,
        &module_name,
        is_vendoring,
        &python_cmd,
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
        Lang::Python if is_vendoring => format!("{} -m venv venv", python_cmd),
        _ => String::new(),
    };

    if let Err(e) = copy_templates(
        template_dir,
        &project_dir,
        structure_version,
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
        custom_python.as_deref(),
    );

    let run_hint = toolchain::run_hint(lang, &project_dir, is_vendoring, custom_python.as_deref());
    print_success(&project_name, &run_hint);

    print::done("Generating");
}

fn copy_templates(
    template_dir: &include_dir::Dir,
    project_dir: &Path,
    structure_version: &str,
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

        let rel_path = entry
            .path()
            .strip_prefix(template_dir.path())
            .map_err(|e| e.to_string())?;

        let target: PathBuf = std::iter::once(project_dir.as_os_str().to_os_string())
            .chain(rel_path.components().map(|component| {
                let segment = component.as_os_str().to_string_lossy();
                segment
                    .strip_suffix(template::STRIP_EXT)
                    .unwrap_or(&segment)
                    .into()
            }))
            .collect();

        if entry.as_dir().is_some() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            print::done(&format!("Create dir `{}`", print::colored_path(&target)));
        } else if let Some(file) = entry.as_file() {
            let raw_content = file.contents_utf8().ok_or("Invalid UTF-8 template file")?;
            let content = template::render(
                raw_content,
                structure_version,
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
    custom_python: Option<&str>,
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
                let python = toolchain::python_cmd(dir, false, custom_python);

                if !python.is_empty() {
                    exec::run_all(
                        dir,
                        &[vec![python, "-m".into(), "venv".into(), "venv".into()]],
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

            let build_cmds: Vec<Vec<String>> = toolchain::TS_BUILD_TOOLS
                .iter()
                .filter_map(|tool| toolchain::find_node_tool(dir, tool))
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
    let mut prompt_msg = "Enter project name (ex: myproject): ";

    loop {
        let name = input::read(prompt_msg);

        if name.is_empty() {
            prompt_msg = "Project name cannot be empty. Enter another name: ";
        } else if name.contains(' ') {
            prompt_msg = "Project name cannot contain space. Enter another name: ";
        } else if Path::new(&name).exists() {
            prompt_msg = "Project already exists. Enter another name: ";
        } else {
            return name;
        }
    }
}

fn ask_non_empty(initial: &str, label: &str) -> String {
    let mut prompt_msg = initial.to_string();

    loop {
        let value = input::read(&prompt_msg);

        if !value.is_empty() {
            return value;
        }

        prompt_msg = format!("{} cannot be empty. Enter another name: ", label);
    }
}

fn ask_disable(msg: &str) -> bool {
    let answer = input::read(&format!(
        "{}, Type '{}' and press {} if you don't want to use it: ",
        msg,
        "n".bright_white().bold(),
        "Enter".bright_white().bold()
    ));

    answer.eq_ignore_ascii_case("n")
}

fn ask_python_cmd(dir: &Path) -> String {
    let mut prompt_msg = "Enter Python command you want to use: ".to_string();

    loop {
        let cmd = input::read(&prompt_msg);

        if cmd.is_empty() {
            prompt_msg = "Python command cannot be empty. Enter a valid command: ".into();
        } else if !toolchain::VALID_PYTHON_CMDS.contains(&cmd.as_str()) {
            prompt_msg = format!(
                "`{}` is not a recognized Python command. Enter a valid command: ",
                cmd.bright_red()
            );
        } else if !exec::exists(dir, &[&cmd]) {
            prompt_msg = format!(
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
    structure_version: &str,
    project: &str,
    module: &str,
    is_vendoring: bool,
    python_cmd: &str,
) {
    print::plain("\n");
    print::info("Project Summary");

    print::plain(&format!(
        "\nLanguage: {}",
        lang.display_name().bright_magenta().bold()
    ));
    print::plain(&format!(
        "Structure version: {}",
        structure_version.bright_yellow().bold()
    ));
    print::plain(&format!("Project name: {}", project));

    if lang == Lang::Go {
        print::plain(&format!("Go module: {}", module));
        print::plain(&format!(
            "Vendoring: {}",
            if is_vendoring { "yes" } else { "no" }
        ));
    } else if lang == Lang::Python {
        print::plain(&format!(
            "Virtual environment (venv): {}",
            if is_vendoring { "yes" } else { "no" }
        ));
        print::plain(&format!("Python command: {}", python_cmd.bright_cyan()));
    }

    print::plain("\n");
}

fn print_success(project: &str, run_cmd: &str) {
    print::plain("");
    print::info("Project Generated");

    print::plain("\nTo get started, you can enter to your project directory:\n");
    print::plain(&format!(
        "    {} {}",
        "cd".bright_cyan(),
        project.bright_cyan()
    ));

    print::plain("\nthen, run your application (for example):\n");
    print::plain(&format!("    {}", run_cmd.bright_cyan()));

    print::plain("\nOnce the application is running, it will be available at:\n");
    print::plain(&format!("    {}", "http://localhost:8080".bright_blue()));

    print::plain("\nFor example, you can try:\n");
    print::plain(&format!(
        "    {} {}\n",
        "curl".bright_cyan(),
        "http://localhost:8080/todos".bright_blue()
    ));
}
