use serde_json::Value as Json;
use std::fs;
use std::path::{Path, PathBuf};
use toml::Value as Toml;

use crate::utils::{fs as ufs, print};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Go,
    Python,
    TypeScript,
    NodeJS,
    Rust,
}

impl Lang {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "go" => Some(Self::Go),
            "python" | "py" => Some(Self::Python),
            "typescript" | "ts" => Some(Self::TypeScript),
            "nodejs" | "node" => Some(Self::NodeJS),
            "rust" | "rs" => Some(Self::Rust),
            _ => None,
        }
    }

    pub fn detect(dir: &Path) -> Option<Self> {
        if !dir.is_dir() {
            return None;
        }

        if has_ext(dir, "py")
            || has_any(
                dir,
                &[
                    "requirements.txt",
                    "pyproject.toml",
                    "setup.py",
                    "main.py",
                    "__init__.py",
                ],
            )
        {
            return Some(Self::Python);
        }

        if has_ext(dir, "go") || has_any(dir, &["go.mod", "go.sum", "main.go"]) {
            return Some(Self::Go);
        }

        if has_ext(dir, "rs") || has_any(dir, &["Cargo.toml", "src/main.rs"]) {
            return Some(Self::Rust);
        }

        if has_ext(dir, "ts")
            || dir.join("tsconfig.json").exists()
            || (dir.join("package.json").exists() && dir.join("main.ts").exists())
        {
            return Some(Self::TypeScript);
        }

        if has_ext(dir, "js") || has_any(dir, &["package.json", "main.js"]) {
            return Some(Self::NodeJS);
        }

        None
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Go => "Golang",
            Self::Python => "Python",
            Self::TypeScript => "TypeScript",
            Self::NodeJS => "NodeJS",
            Self::Rust => "Rust",
        }
    }

    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Go => "go",
            Self::Python => "python",
            Self::TypeScript => "typescript",
            Self::NodeJS => "nodejs",
            Self::Rust => "rust",
        }
    }

    pub const fn src_dir(self) -> &'static str {
        match self {
            Self::Rust => "src",
            _ => "",
        }
    }

    pub const fn ext(self) -> &'static str {
        match self {
            Self::Go => ".go",
            Self::Python => ".py",
            Self::TypeScript => ".ts",
            Self::NodeJS => ".js",
            Self::Rust => ".rs",
        }
    }

    pub fn read_module_name(self, dir: &Path) -> String {
        match self {
            Self::Go => fs::read_to_string(dir.join("go.mod"))
                .ok()
                .and_then(|s| {
                    s.lines()
                        .find_map(|l| l.strip_prefix("module "))
                        .and_then(|rest| rest.split_whitespace().next())
                        .map(String::from)
                })
                .unwrap_or_default(),

            Self::Python => read_toml(dir.join("pyproject.toml"), "project", "name")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| ufs::dir_name(dir)),

            Self::TypeScript | Self::NodeJS => fs::read_to_string(dir.join("package.json"))
                .ok()
                .and_then(|s| serde_json::from_str::<Json>(&s).ok())
                .and_then(|j| j.get("name")?.as_str().map(String::from))
                .unwrap_or_default(),

            Self::Rust => read_toml(dir.join("Cargo.toml"), "package", "name").unwrap_or_default(),
        }
    }

    pub fn register_rust_mod(self, target: &Path) {
        if self != Self::Rust || !target.exists() {
            return;
        }

        let Some(parent) = target.parent() else {
            return;
        };

        let mod_name = if target.is_file() {
            target.file_stem().and_then(|s| s.to_str()).unwrap_or("")
        } else {
            target.file_name().and_then(|s| s.to_str()).unwrap_or("")
        };

        if mod_name.is_empty() || mod_name == "mod" {
            return;
        }

        let stmt = format!("pub mod {};", mod_name);

        for file in ["lib.rs", "mod.rs"] {
            let mod_path = parent.join(file);

            let Ok(content) = fs::read_to_string(&mod_path) else {
                continue;
            };

            if content.contains(&stmt) {
                continue;
            }

            let updated = format!("{}\n{}\n", content.trim_end_matches(['\r', '\n']), stmt);

            if fs::write(&mod_path, updated).is_ok() {
                print::done(&format!(
                    "Mod/lib file `{}` inside `{}` has been updated",
                    print::colored_path(file),
                    print::colored_path(parent)
                ));
            }
        }
    }
}

fn has_any(dir: &Path, files: &[&str]) -> bool {
    files.iter().any(|f| dir.join(f).exists())
}

fn has_ext(dir: &Path, ext: &str) -> bool {
    fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some(ext))
}

fn read_toml(path: PathBuf, section: &str, key: &str) -> Option<String> {
    let parsed = fs::read_to_string(path).ok()?.parse::<Toml>().ok()?;

    parsed.get(section)?.get(key)?.as_str().map(String::from)
}
