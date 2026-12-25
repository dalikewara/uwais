use std::path::{Path, PathBuf};

use crate::core::lang::Lang;
use crate::core::template::{self, Part};
use crate::utils::{fs, print, version};

pub fn run(part_str: &str, names: &[String], version_arg: Option<&str>) {
    if names.is_empty() {
        print::done("Nothing to be added");
        return;
    }

    let Some(structure_version) = version::resolve_structure_version(version_arg) else {
        print::err("The structure version is invalid", "");
        return;
    };

    let Some(part) = Part::parse(part_str) else {
        print::err("The template part is invalid", "");
        return;
    };

    let current_dir = fs::cwd();

    let Some(lang) = Lang::detect(&current_dir) else {
        print::err("The language is invalid", "");
        return;
    };

    let Some(template_dir) = template::embedded_dir(structure_version, lang) else {
        print::err("Structure template not found", "");
        return;
    };

    let project_name = fs::dir_name(&current_dir);
    let module_name = lang.read_module_name(&current_dir);

    print::info("Adding template(s)");

    let templates: Vec<(&Path, &str)> = template::walk_entries(template_dir)
        .into_iter()
        .filter_map(|entry| {
            let content = entry.as_file()?.contents_utf8()?;
            let rel_path = entry.path().strip_prefix(template_dir.path()).ok()?;
            let rel_str = rel_path.to_string_lossy();

            if !rel_str.contains(template::TEMPLATE_TOKEN) {
                return None;
            }

            let matches = match part {
                Part::Common | Part::Domain => rel_str.contains(part.dir_name()),
                Part::Feature => {
                    rel_str.contains(Part::Feature.dir_name())
                        || rel_str.contains(Part::Domain.dir_name())
                }
            };

            matches.then_some((rel_path, content))
        })
        .collect();

    let mut created: Vec<PathBuf> = Vec::new();

    for name in names {
        for &(rel_path, raw_content) in &templates {
            let target = resolve_target(&current_dir, rel_path, name);

            if target.exists() {
                print::warn(
                    &format!("File `{}` already exists", print::colored_path(&target)),
                    "Skipping",
                );
                continue;
            }

            let parent_existed = target.parent().is_some_and(Path::exists);
            let content = template::render(
                raw_content,
                structure_version,
                lang,
                &project_name,
                &module_name,
                "",
                Some(name),
            );

            if let Err(e) = fs::create_file(&target, &content) {
                print::warn(
                    &format!("Failed to create file `{}`", print::colored_path(&target)),
                    &e,
                );

                for path in created.into_iter().rev() {
                    fs::remove_any(&path);
                }

                return;
            }

            print::done(&format!("Create file `{}`", print::colored_path(&target)));
            created.push(target.clone());

            if let Some(parent) = target.parent() {
                if !parent_existed {
                    created.push(parent.to_path_buf());
                    lang.register_rust_mod(parent);
                }
            }

            lang.register_rust_mod(&target);
        }
    }

    print::done("Adding template(s)");
}

fn resolve_target(base_dir: &Path, rel_path: &Path, name: &str) -> PathBuf {
    std::iter::once(base_dir.as_os_str().to_os_string())
        .chain(rel_path.components().map(|component| {
            let segment = component.as_os_str().to_string_lossy();
            let stripped = segment
                .strip_suffix(template::STRIP_EXT)
                .unwrap_or(&segment);

            stripped.replace(template::TEMPLATE_TOKEN, name).into()
        }))
        .collect()
}
