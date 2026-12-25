use std::fs;
use std::path::{Path, PathBuf};

use crate::core::lang::Lang;
use crate::core::template::{self, Part};
use crate::core::{dependency, source, toolchain};
use crate::utils::{exec, fs as ufs, input, print, version};

const DEP_HINT: &str = "This may cause missing dependencies";

pub fn run(part_str: &str, names: &[String], source_input: &str, version_arg: Option<&str>) {
    if names.is_empty() {
        print::done("Nothing to be imported");
        return;
    }

    let current_dir = ufs::cwd();

    let Some(lang) = Lang::detect(&current_dir) else {
        print::err("The current project language is invalid", "");
        return;
    };

    let Some(ver) = version::resolve_structure_version(version_arg) else {
        print::err(
            "Checking structure version",
            "The structure version is invalid",
        );
        return;
    };

    if template::embedded_dir(ver, lang).is_none() {
        print::err("Checking structure version", "Structure template not found");
        return;
    }

    let Some(part) = Part::parse(part_str) else {
        print::err("Checking structure part", "The structure part is invalid");
        return;
    };

    print::info("Providing source");

    let (source_dir, temp_dir) = match source::fetch_project(source_input) {
        Ok(res) => res,
        Err(e) => {
            print::err("Providing source", &e);
            return;
        }
    };

    import_from_dir(part, names, lang, &current_dir, &source_dir);

    if let Some(tmp) = temp_dir {
        ufs::remove_any(&tmp);
    }
}

fn import_from_dir(
    part: Part,
    names: &[String],
    lang: Lang,
    current_dir: &Path,
    source_dir: &Path,
) {
    print::info("Validating source");

    let Some(source_lang) = Lang::detect(source_dir) else {
        print::err(
            "Validating source",
            "The source project language is invalid",
        );
        return;
    };

    if source_lang != lang {
        print::err(
            "Validating source",
            "The language of the current project and the source project do not match",
        );
        return;
    }

    let src_root = source_dir.join(lang.src_dir());
    let dst_root = current_dir.join(lang.src_dir());

    if !src_root.join(part.dir_name()).is_dir() {
        print::err(
            "Validating source",
            &format!(
                "Expected `{}` directory in source project",
                print::colored_path(part.dir_name())
            ),
        );
        return;
    }

    if !dst_root.join(part.dir_name()).is_dir() {
        print::err(
            "Validating source",
            &format!(
                "Expected `{}` directory in current project",
                print::colored_path(part.dir_name())
            ),
        );
        return;
    }

    let src_mod = lang.read_module_name(source_dir);
    let dst_mod = lang.read_module_name(current_dir);

    print::info("Importing");

    let mut external_cmds = Vec::new();

    for name in names {
        let Some(rel) = find_source_entry(part, name, &src_root, lang) else {
            continue;
        };

        let src_path = src_root.join(&rel);
        let mut dst_path = dst_root.join(&rel);

        if dst_path.exists() {
            let Some(renamed) = ask_rename(&dst_path, &rel, lang) else {
                continue;
            };

            dst_path = renamed;
        }

        let mut pairs = Vec::new();

        if src_path.is_file() {
            pairs.push((src_path, dst_path));
        } else if src_path.is_dir() {
            pairs.push((src_path.clone(), dst_path.clone()));

            for entry in fs::read_dir(&src_path).into_iter().flatten().flatten() {
                let path = entry.path();

                if let Some(fname) = path.file_name() {
                    pairs.push((path.clone(), dst_path.join(fname)));
                }
            }

            let (dep_paths, externals) = dependency::collect(&src_root, name);

            for dep in dep_paths {
                if let Ok(dep_rel) = dep.strip_prefix(&src_root) {
                    pairs.push((dep.clone(), dst_root.join(dep_rel)));
                }
            }

            for ext in externals {
                external_cmds.extend(toolchain::install_pkg_cmds(lang, current_dir, &ext));
            }
        }

        for (src, dst) in pairs {
            if src.is_file() {
                copy_file(&src, &dst, lang, &src_mod, &dst_mod);
                lang.register_rust_mod(&dst);
            } else if src.is_dir() {
                match fs::create_dir_all(&dst) {
                    Ok(()) => print::done(&format!("Create dir `{}`", print::colored_path(&dst))),
                    Err(_) => print::warn(
                        &format!("Failed to create dir `{}`", print::colored_path(&dst)),
                        "Skipping",
                    ),
                }

                lang.register_rust_mod(&dst);
            }
        }
    }

    exec::run_all(current_dir, &external_cmds, DEP_HINT);
    print::done("Importing");
}

fn find_source_entry(part: Part, name: &str, src_root: &Path, lang: Lang) -> Option<PathBuf> {
    let mut rel = Path::new(part.dir_name()).join(name);

    if src_root.join(&rel).exists() {
        return Some(rel);
    }

    if matches!(part, Part::Common | Part::Domain) && !name.ends_with(lang.ext()) {
        rel = Path::new(part.dir_name()).join(format!("{}{}", name, lang.ext()));

        if src_root.join(&rel).exists() {
            return Some(rel);
        }
    }

    print::warn(
        &format!(
            "`{}` does not exist in the source project",
            print::colored_path(&rel)
        ),
        "Skipping",
    );

    None
}

fn ask_rename(dst: &Path, rel: &Path, lang: Lang) -> Option<PathBuf> {
    print::warn(
        &format!(
            "Cannot import `{}` because it already exists",
            print::colored_path(rel)
        ),
        "",
    );
    println!();

    if !input::read_confirm("Do you want to copy and rename the imported file/directory?") {
        print::warn(&format!("Skipping: {}", print::colored_path(rel)), "");
        return None;
    }

    let parent = dst.parent().unwrap_or(Path::new("."));
    let mut msg = "Copy and rename to: ";

    loop {
        let mut new_name = input::read(msg);

        if new_name.is_empty() {
            msg = "Name can't be empty, please enter a valid one: ";
            continue;
        }

        if dst.is_file() && !new_name.ends_with(lang.ext()) {
            new_name.push_str(lang.ext());
        }

        let candidate = parent.join(&new_name);

        if candidate.exists() {
            msg = "A file/directory with that name already exists. Enter a different name: ";
            continue;
        }

        println!();
        return Some(candidate);
    }
}

fn copy_file(src: &Path, dst: &Path, lang: Lang, src_mod: &str, dst_mod: &str) {
    let label = format!("Create file `{}`", print::colored_path(dst));
    print::info(&label);

    if dst.exists() {
        print::warn(
            &format!("File `{}` already exists", print::colored_path(dst)),
            "Skipping",
        );
        return;
    }

    let Ok(mut content) = fs::read_to_string(src) else {
        print::warn(
            &format!("Failed to read `{}`", print::colored_path(src)),
            "Skipping",
        );
        return;
    };

    if lang == Lang::Go && !src_mod.is_empty() && !dst_mod.is_empty() && src_mod != dst_mod {
        for prefix in ["import \"", "\t\"", "    \"", "   \""] {
            content = content.replace(
                &format!("{}{}/", prefix, src_mod),
                &format!("{}{}/", prefix, dst_mod),
            );
        }
    }

    match ufs::create_file(dst, &content) {
        Ok(()) => print::done(&label),
        Err(_) => print::warn(
            &format!("Failed to create `{}`", print::colored_path(dst)),
            "Skipping",
        ),
    }
}
