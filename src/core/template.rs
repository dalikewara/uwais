use include_dir::{include_dir, Dir, DirEntry};
use std::path::Path;

use crate::core::lang::Lang;
use crate::utils::string;

pub const TEMPLATE_TOKEN: &str = "__template";
pub const STRIP_EXT: &str = ".txt";

const PLACEHOLDER_STRUCTURE_VERSION: &str = "{{STRUCTURE_VERSION}}";
const PLACEHOLDER_PROJECT_NAME: &str = "{{PROJECT_NAME}}";
const PLACEHOLDER_MODULE_NAME: &str = "{{MODULE_NAME}}";
const PLACEHOLDER_LANGUAGE_NAME: &str = "{{LANGUAGE_NAME}}";
const PLACEHOLDER_LANGUAGE_EXTENSION: &str = "{{LANGUAGE_EXTENSION}}";
const PLACEHOLDER_VENDORING_SCRIPT: &str = "{{VENDORING_SCRIPT}}";
const PLACEHOLDER_TEMPLATE_NAME: &str = "{{TEMPLATE_NAME}}";
const PLACEHOLDER_TEMPLATE_NAME_PASCAL: &str = "{{TEMPLATE_NAME_PASCAL_CASE}}";

static STRUCTURE_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/structure");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Common,
    Domain,
    Feature,
}

impl Part {
    pub fn parse(input: &str) -> Option<Self> {
        match input.trim() {
            "common" => Some(Self::Common),
            "domain" => Some(Self::Domain),
            "feature" | "features" => Some(Self::Feature),
            _ => None,
        }
    }

    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Domain => "domain",
            Self::Feature => "features",
        }
    }

    pub const fn json_key(self) -> &'static str {
        match self {
            Self::Common => "commons",
            Self::Domain => "domains",
            Self::Feature => "features",
        }
    }
}

pub fn embedded_dir(version: &str, lang: Lang) -> Option<&'static Dir<'static>> {
    STRUCTURE_DIR.get_dir(Path::new(version).join(lang.dir_name()))
}

pub fn walk_entries<'a>(dir: &'a Dir<'a>) -> Vec<&'a DirEntry<'a>> {
    let mut entries = Vec::new();

    for entry in dir.entries() {
        entries.push(entry);

        if let DirEntry::Dir(subdir) = entry {
            entries.extend(walk_entries(subdir));
        }
    }

    entries
}

pub fn render(
    content: &str,
    version: &str,
    lang: Lang,
    project_name: &str,
    module_name: &str,
    vendoring_script: &str,
    template_name: Option<&str>,
) -> String {
    let mut rendered = content
        .replace(PLACEHOLDER_STRUCTURE_VERSION, version)
        .replace(PLACEHOLDER_PROJECT_NAME, project_name)
        .replace(PLACEHOLDER_MODULE_NAME, module_name)
        .replace(PLACEHOLDER_LANGUAGE_NAME, lang.dir_name())
        .replace(PLACEHOLDER_LANGUAGE_EXTENSION, lang.ext())
        .replace(PLACEHOLDER_VENDORING_SCRIPT, vendoring_script);

    if let Some(name) = template_name {
        rendered = rendered.replace(PLACEHOLDER_TEMPLATE_NAME, name).replace(
            PLACEHOLDER_TEMPLATE_NAME_PASCAL,
            &string::to_pascal_case(name),
        );
    }

    rendered
}
