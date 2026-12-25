use std::fs;
use std::path::{Path, PathBuf};

use crate::core::lang::Lang;
use crate::core::template::{self, Part};
use crate::core::{dependency, source, toolchain};
use crate::utils::{exec, fs as ufs, input, print, version};

const DEP_HINT: &str = "This may cause missing dependencies";
const GO_IMPORT_PREFIXES: &[&str] = &["import \"", "\t\"", "    \"", "   \""];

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

    let Some(structure_version) = version::resolve_structure_version(version_arg) else {
        print::err(
            "Checking structure version",
            "The structure version is invalid",
        );
        return;
    };

    if template::embedded_dir(structure_version, lang).is_none() {
        print::err("Checking structure version", "Structure template not found");
        return;
    }

    let Some(part) = Part::parse(part_str) else {
        print::err("Checking structure part", "The structure part is invalid");
        return;
    };

    print::info("Providing source");

    let (source_dir, temp_dir) = match source::fetch_project(source_input) {
        Ok(result) => result,
        Err(e) => {
            print::err("Providing source", &e);
            return;
        }
    };

    import_from_dir(part, names, lang, &current_dir, &source_dir);

    if let Some(dir) = temp_dir {
        ufs::remove_any(&dir);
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

    let src_module = lang.read_module_name(source_dir);
    let dst_module = lang.read_module_name(current_dir);

    print::info("Importing");

    let mut external_cmds = Vec::new();

    for name in names {
        let Some(rel_path) = find_source_entry(part, name, &src_root, lang) else {
            continue;
        };

        let src_path = src_root.join(&rel_path);
        let mut dst_path = dst_root.join(&rel_path);

        if dst_path.exists() {
            let Some(renamed) = ask_rename(&dst_path, &rel_path, lang) else {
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
                let entry_path = entry.path();

                if let Some(file_name) = entry_path.file_name() {
                    pairs.push((entry_path.clone(), dst_path.join(file_name)));
                }
            }

            let (dep_paths, externals) = dependency::collect(&src_root, name);

            for dep_path in dep_paths {
                if let Ok(dep_rel) = dep_path.strip_prefix(&src_root) {
                    pairs.push((dep_path.clone(), dst_root.join(dep_rel)));
                }
            }

            for external_pkg in externals {
                external_cmds.extend(toolchain::install_pkg_cmds(
                    lang,
                    current_dir,
                    &external_pkg,
                ));
            }
        }

        for (src, dst) in pairs {
            if src.is_file() {
                copy_file(&src, &dst, lang, &src_module, &dst_module);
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
    let mut rel_path = Path::new(part.dir_name()).join(name);

    if src_root.join(&rel_path).exists() {
        return Some(rel_path);
    }

    if matches!(part, Part::Common | Part::Domain) && !name.ends_with(lang.ext()) {
        rel_path = Path::new(part.dir_name()).join(format!("{}{}", name, lang.ext()));

        if src_root.join(&rel_path).exists() {
            return Some(rel_path);
        }
    }

    print::warn(
        &format!(
            "`{}` does not exist in the source project",
            print::colored_path(&rel_path)
        ),
        "Skipping",
    );

    None
}

fn ask_rename(dst: &Path, rel_path: &Path, lang: Lang) -> Option<PathBuf> {
    print::warn(
        &format!(
            "Cannot import `{}` because it already exists",
            print::colored_path(rel_path)
        ),
        "",
    );
    println!();

    if !input::read_confirm("Do you want to copy and rename the imported file/directory?") {
        print::warn(&format!("Skipping: {}", print::colored_path(rel_path)), "");
        return None;
    }

    let parent = dst.parent().unwrap_or(Path::new("."));
    let mut prompt_msg = "Copy and rename to: ";

    loop {
        let mut new_name = input::read(prompt_msg);

        if new_name.is_empty() {
            prompt_msg = "Name can't be empty, please enter a valid one: ";
            continue;
        }

        if dst.is_file() && !new_name.ends_with(lang.ext()) {
            new_name.push_str(lang.ext());
        }

        let candidate = parent.join(&new_name);

        if candidate.exists() {
            prompt_msg = "A file/directory with that name already exists. Enter a different name: ";
            continue;
        }

        println!();
        return Some(candidate);
    }
}

fn copy_file(src: &Path, dst: &Path, lang: Lang, src_module: &str, dst_module: &str) {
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

    if lang == Lang::Go
        && !src_module.is_empty()
        && !dst_module.is_empty()
        && src_module != dst_module
    {
        for prefix in GO_IMPORT_PREFIXES {
            content = content.replace(
                &format!("{}{}/", prefix, src_module),
                &format!("{}{}/", prefix, dst_module),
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
