use std::path::Path;

use crate::core::lang::Lang;
use crate::utils::{exec, os};

pub const VALID_PYTHON_CMDS: &[&str] = &[
    "py",
    "python.exe",
    "python3.exe",
    "py.exe",
    "python",
    "python3",
];

pub const TS_BUILD_TOOLS: &[&str] = &["tsc", "tsc-alias"];

const GO_CMDS: &[&str] = &["go"];
const CARGO_CMDS: &[&str] = &["cargo"];
const PYTHON_CMDS_UNIX: &[&str] = &["python", "python3"];
const PIP_CMDS_WIN: &[&str] = &["pip.exe", "pip3.exe", "pip", "pip3"];
const PIP_CMDS_UNIX: &[&str] = &["pip", "pip3"];
const NPM_CMDS_WIN: &[&str] = &["npm.cmd", "npm.ps1", "npm"];
const NPM_CMDS_UNIX: &[&str] = &["npm"];
const NPX_CMDS_WIN: &[&str] = &["npx.cmd", "npx.ps1", "npx"];
const NPX_CMDS_UNIX: &[&str] = &["npx"];

const VENV_DIR: &str = "venv";
const VENV_BIN_WIN: &str = "Scripts";
const VENV_BIN_UNIX: &str = "bin";

pub fn pkg_manager(lang: Lang, dir: &Path, is_vendoring: bool) -> String {
    match lang {
        Lang::Go => find_first(dir, GO_CMDS),
        Lang::Rust => find_first(dir, CARGO_CMDS),

        Lang::NodeJS | Lang::TypeScript => find_first(
            dir,
            if os::is_windows() {
                NPM_CMDS_WIN
            } else {
                NPM_CMDS_UNIX
            },
        ),

        Lang::Python => {
            let names = if os::is_windows() {
                PIP_CMDS_WIN
            } else {
                PIP_CMDS_UNIX
            };

            if is_vendoring {
                let venv_cmds: Vec<String> = names.iter().map(|name| venv_bin(name)).collect();
                let refs: Vec<&str> = venv_cmds.iter().map(String::as_str).collect();

                find_first(dir, &refs)
            } else {
                find_first(dir, names)
            }
        }
    }
}

pub fn python_cmd(dir: &Path, is_vendoring: bool, custom: Option<&str>) -> String {
    if let Some(custom_cmd) = custom {
        if is_vendoring {
            let venv_cmd = venv_bin(custom_cmd);

            if exec::exists(dir, &[&venv_cmd]) {
                return venv_cmd;
            }
        }

        return custom_cmd.to_string();
    }

    let names = if os::is_windows() {
        VALID_PYTHON_CMDS
    } else {
        PYTHON_CMDS_UNIX
    };

    if is_vendoring {
        let venv_cmds: Vec<String> = names.iter().map(|name| venv_bin(name)).collect();
        let refs: Vec<&str> = venv_cmds.iter().map(String::as_str).collect();
        let found = find_first(dir, &refs);

        if !found.is_empty() {
            return found;
        }
    }

    find_first(dir, names)
}

pub fn install_pkg_cmds(lang: Lang, dir: &Path, pkg: &str) -> Vec<Vec<String>> {
    let parts: Vec<String> = pkg.split_whitespace().map(String::from).collect();

    if parts.is_empty() {
        return vec![];
    }

    let manager = pkg_manager(lang, dir, dir.join(VENV_DIR).is_dir());

    if manager.is_empty() {
        return vec![];
    }

    let subcmd = match lang {
        Lang::Go => "get",
        Lang::Python | Lang::NodeJS | Lang::TypeScript => "install",
        Lang::Rust => "add",
    };

    let mut cmd = vec![manager.clone(), subcmd.into()];
    cmd.extend(parts);

    if lang == Lang::Python {
        vec![
            cmd,
            vec![
                manager,
                "freeze".into(),
                ">".into(),
                "requirements.txt".into(),
            ],
        ]
    } else {
        vec![cmd]
    }
}

pub fn find_node_tool(dir: &Path, tool: &str) -> Option<Vec<String>> {
    let bin_dir = Path::new(".").join("node_modules").join(".bin");
    let mut candidates: Vec<Vec<String>> = Vec::new();

    if os::is_windows() {
        candidates.push(vec![bin_dir
            .join(format!("{}.cmd", tool))
            .to_string_lossy()
            .into()]);
        candidates.push(vec![bin_dir
            .join(format!("{}.ps1", tool))
            .to_string_lossy()
            .into()]);

        for &npx in NPX_CMDS_WIN {
            candidates.push(vec![npx.into(), tool.into()]);
        }
    } else {
        for &npx in NPX_CMDS_UNIX {
            candidates.push(vec![npx.into(), tool.into()]);
        }
    }

    candidates.push(vec![bin_dir.join(tool).to_string_lossy().into()]);
    candidates.push(vec![tool.into()]);

    candidates.into_iter().find(|candidate| {
        let refs: Vec<&str> = candidate.iter().map(String::as_str).collect();

        exec::exists(dir, &refs)
    })
}

pub fn run_hint(lang: Lang, dir: &Path, is_vendoring: bool, custom_py: Option<&str>) -> String {
    match lang {
        Lang::Go => "go run main.go".into(),
        Lang::Python => format!("{} main.py", python_cmd(dir, is_vendoring, custom_py)),
        Lang::TypeScript => format!(
            "node {}",
            Path::new(".").join("dist").join("main.js").display()
        ),
        Lang::NodeJS => "node main.js".into(),
        Lang::Rust => "cargo run".into(),
    }
}

fn find_first(dir: &Path, candidates: &[&str]) -> String {
    candidates
        .iter()
        .find(|&&candidate| exec::exists(dir, &[candidate]))
        .map(|&candidate| candidate.to_string())
        .unwrap_or_default()
}

fn venv_bin(cmd: &str) -> String {
    let bin_dir = if os::is_windows() {
        VENV_BIN_WIN
    } else {
        VENV_BIN_UNIX
    };

    Path::new(VENV_DIR)
        .join(bin_dir)
        .join(cmd)
        .to_string_lossy()
        .into_owned()
}
