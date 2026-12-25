use serde_json::Value as Json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::template::Part;

const DEPENDENCY_FILE: &str = "dependency.json";

/// Recursively reads `dependency.json` files inside features to gather
/// all dependent internal files and external package names.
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

        let Ok(raw) = fs::read_to_string(&dep_file) else {
            continue;
        };

        let Ok(json) = serde_json::from_str::<Json>(&raw) else {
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

        if let Some(exts) = json.get("externals").and_then(Json::as_array) {
            externals.extend(exts.iter().filter_map(Json::as_str).map(String::from));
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
                .is_some_and(|n| n.eq_ignore_ascii_case(DEPENDENCY_FILE))
        {
            queue.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::fs as ufs;

    #[test]
    fn collects_transitive_and_cyclic_dependencies() {
        let root = std::env::temp_dir().join(ufs::temp_dir("deps-test"));

        fs::create_dir_all(root.join("domain")).unwrap();
        fs::create_dir_all(root.join("common")).unwrap();
        fs::create_dir_all(root.join("features/a")).unwrap();
        fs::create_dir_all(root.join("features/b")).unwrap();

        fs::write(root.join("domain/a.go"), "package domain").unwrap();
        fs::write(root.join("common/util.go"), "package common").unwrap();
        fs::write(root.join("features/b/usecase.go"), "package b").unwrap();
        fs::write(
            root.join("features/a/dependency.json"),
            r#"{"domains":["a.go"],"features":["b"],"externals":["pkg-a"]}"#,
        )
        .unwrap();
        fs::write(
            root.join("features/b/dependency.json"),
            r#"{"commons":["util.go"],"features":["a"],"externals":["pkg-b"]}"#,
        )
        .unwrap();

        let (paths, mut externals) = collect(&root, "a");
        externals.sort();

        assert!(paths.contains(&root.join("domain/a.go")));
        assert!(paths.contains(&root.join("common/util.go")));
        assert!(paths.contains(&root.join("features/b/usecase.go")));
        assert_eq!(externals, vec!["pkg-a", "pkg-b"]);

        let _ = fs::remove_dir_all(&root);
    }
}
