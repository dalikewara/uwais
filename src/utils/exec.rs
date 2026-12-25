use colored::Colorize;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use crate::utils::{fs, print};

pub fn run(dir: &Path, args: &[String]) -> Result<ExitStatus, String> {
    let (cmd_args, redirect_file) = split_redirect(args);
    let mut cmd = prepare(dir, cmd_args)?;

    if let Some(filename) = redirect_file {
        let out = File::create(resolve_dir(dir).join(filename)).map_err(|e| e.to_string())?;
        cmd.stdout(Stdio::from(out)).stderr(Stdio::inherit());
    }

    cmd.status().map_err(|e| e.to_string())
}

pub fn spawn(dir: &Path, args: &[&str]) -> Result<Child, String> {
    let owned: Vec<String> = args.iter().map(|s| (*s).into()).collect();

    prepare(dir, &owned)?.spawn().map_err(|e| e.to_string())
}

pub fn run_all(dir: &Path, commands: &[Vec<String>], failure_hint: &str) {
    for cmd in commands {
        let label = format!("Exec `{}`", cmd.join(" ").bright_cyan());
        print::info(&label);

        match run(dir, cmd) {
            Ok(_) => print::done(&label),
            Err(e) => print::warn(&label, &format!("{} => {}", e, failure_hint)),
        }
    }
}

pub fn exists(dir: &Path, cmd: &[&str]) -> bool {
    let Some(&last) = cmd.last() else {
        return false;
    };

    let name = last
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(last)
        .trim_end_matches(".exe")
        .trim_end_matches(".cmd")
        .trim_end_matches(".ps1");

    let flag = match name {
        "go" => "version",
        "npm" | "npx" => "-v",
        "python" | "python3" | "py" | "pip" | "pip3" | "git" | "node" | "cargo" | "tsc"
        | "tsc-alias" => "--version",
        _ => return false,
    };

    let mut args: Vec<String> = cmd.iter().map(|s| (*s).into()).collect();
    args.push(flag.into());

    prepare(dir, &args)
        .and_then(|mut c| {
            c.stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| e.to_string())
        })
        .is_ok_and(|s| s.success())
}

fn split_redirect(args: &[String]) -> (&[String], Option<&str>) {
    if args.len() >= 3 && args[args.len() - 2] == ">" {
        (&args[..args.len() - 2], Some(args[args.len() - 1].as_str()))
    } else {
        (args, None)
    }
}

fn resolve_dir(dir: &Path) -> PathBuf {
    let base = if dir.is_dir() {
        dir.to_path_buf()
    } else {
        fs::cwd()
    };

    let canon = base.canonicalize().unwrap_or(base);
    let lossy = canon.to_string_lossy();

    match lossy.strip_prefix(r"\\?\") {
        Some(stripped) => PathBuf::from(stripped),
        None => canon,
    }
}

fn prepare(dir: &Path, args: &[String]) -> Result<Command, String> {
    let program = args
        .first()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or("Empty command")?;

    let work_dir = resolve_dir(dir);
    let path = PathBuf::from(program);

    let resolved =
        if !path.is_absolute() && path.components().count() > 1 && work_dir.join(&path).exists() {
            work_dir.join(&path)
        } else {
            path
        };

    let mut cmd = Command::new(resolved);
    cmd.args(&args[1..]).current_dir(work_dir);

    Ok(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_stdout_redirect() {
        let cmd: Vec<String> = ["pip", "freeze", ">", "requirements.txt"]
            .iter()
            .map(|s| (*s).into())
            .collect();

        let (args, file) = split_redirect(&cmd);

        assert_eq!(args, &["pip", "freeze"]);
        assert_eq!(file, Some("requirements.txt"));
    }
}
