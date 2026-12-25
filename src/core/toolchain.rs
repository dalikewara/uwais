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

pub fn pkg_manager(lang: Lang, dir: &Path, is_vendoring: bool) -> String {
    match lang {
        Lang::Go => find_first(dir, &["go"]),
        Lang::Rust => find_first(dir, &["cargo"]),

        Lang::NodeJS | Lang::TypeScript => find_first(
            dir,
            if os::is_windows() {
                &["npm.cmd", "npm.ps1", "npm"]
            } else {
                &["npm"]
            },
        ),

        Lang::Python => {
            let names: &[&str] = if os::is_windows() {
                &["pip.exe", "pip3.exe", "pip", "pip3"]
            } else {
                &["pip", "pip3"]
            };

            if is_vendoring {
                let venv_cmds: Vec<String> = names.iter().map(|n| venv_bin(n)).collect();
                let refs: Vec<&str> = venv_cmds.iter().map(String::as_str).collect();

                find_first(dir, &refs)
            } else {
                find_first(dir, names)
            }
        }
    }
}

pub fn python_cmd(dir: &Path, is_vendoring: bool, custom: Option<&str>) -> String {
    if let Some(c) = custom {
        if is_vendoring {
            let v = venv_bin(c);

            if exec::exists(dir, &[&v]) {
                return v;
            }
        }

        return c.to_string();
    }

    let names: &[&str] = if os::is_windows() {
        VALID_PYTHON_CMDS
    } else {
        &["python", "python3"]
    };

    if is_vendoring {
        let venv_cmds: Vec<String> = names.iter().map(|n| venv_bin(n)).collect();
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

    let pm = pkg_manager(lang, dir, dir.join("venv").is_dir());

    if pm.is_empty() {
        return vec![];
    }

    let subcmd = match lang {
        Lang::Go => "get",
        Lang::Python | Lang::NodeJS | Lang::TypeScript => "install",
        Lang::Rust => "add",
    };

    let mut cmd = vec![pm.clone(), subcmd.into()];
    cmd.extend(parts);

    if lang == Lang::Python {
        vec![
            cmd,
            vec![pm, "freeze".into(), ">".into(), "requirements.txt".into()],
        ]
    } else {
        vec![cmd]
    }
}

pub fn find_node_tool(dir: &Path, tool: &str) -> Option<Vec<String>> {
    let bin = Path::new(".").join("node_modules").join(".bin");
    let mut candidates: Vec<Vec<String>> = Vec::new();

    if os::is_windows() {
        candidates.push(vec![bin
            .join(format!("{}.cmd", tool))
            .to_string_lossy()
            .into()]);
        candidates.push(vec![bin
            .join(format!("{}.ps1", tool))
            .to_string_lossy()
            .into()]);

        for npx in ["npx.cmd", "npx.ps1", "npx"] {
            candidates.push(vec![npx.into(), tool.into()]);
        }
    } else {
        candidates.push(vec!["npx".into(), tool.into()]);
    }

    candidates.push(vec![bin.join(tool).to_string_lossy().into()]);
    candidates.push(vec![tool.into()]);

    candidates.into_iter().find(|c| {
        let refs: Vec<&str> = c.iter().map(String::as_str).collect();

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
        .find(|&&c| exec::exists(dir, &[c]))
        .map(|&c| c.to_string())
        .unwrap_or_default()
}

fn venv_bin(cmd: &str) -> String {
    let sub = if os::is_windows() { "Scripts" } else { "bin" };

    Path::new("venv")
        .join(sub)
        .join(cmd)
        .to_string_lossy()
        .into_owned()
}
