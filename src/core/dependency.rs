use serde_json::Value as Json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::template::Part;

const DEPENDENCY_FILE: &str = "dependency.json";

pub fn collect(src_root: &Path, feature_name: &str) -> (Vec<PathBuf>, Vec<String>) {
    let mut paths = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut externals = HashSet::new();
    let mut visited_deps = HashSet::new();

    let mut queue = vec![src_root
        .join(Part::Feature.dir_name())
        .join(feature_name)
        .join(DEPENDENCY_FILE)];

    while let Some(dep_file) = queue.pop() {
        if !dep_file.is_file() || !visited_deps.insert(dep_file.clone()) {
            continue;
        }

        let Ok(raw_content) = fs::read_to_string(&dep_file) else {
            continue;
        };

        let Ok(json) = serde_json::from_str::<Json>(&raw_content) else {
            continue;
        };

        for part in [Part::Domain, Part::Common, Part::Feature] {
            let Some(items) = json.get(part.json_key()).and_then(Json::as_array) else {
                continue;
            };

            for item in items.iter().filter_map(Json::as_str) {
                let target = src_root.join(part.dir_name()).join(item);

                if target.is_file() && seen_paths.insert(target.clone()) {
                    paths.push(target);
                } else if target.is_dir() {
                    collect_dir(
                        &target,
                        part == Part::Feature,
                        &mut paths,
                        &mut seen_paths,
                        &mut queue,
                    );
                }
            }
        }

        if let Some(external_list) = json.get("externals").and_then(Json::as_array) {
            externals.extend(
                external_list
                    .iter()
                    .filter_map(Json::as_str)
                    .map(String::from),
            );
        }
    }

    (paths, externals.into_iter().collect())
}

fn collect_dir(
    dir: &Path,
    follow_nested: bool,
    paths: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
    queue: &mut Vec<PathBuf>,
) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();

        if seen.insert(path.clone()) {
            paths.push(path.clone());
        }

        if follow_nested
            && path
                .file_name()
                .is_some_and(|file_name| file_name.eq_ignore_ascii_case(DEPENDENCY_FILE))
        {
            queue.push(path);
        }
    }
}
