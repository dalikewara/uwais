use include_dir::{include_dir, Dir, DirEntry};
use std::path::Path;

use crate::core::lang::Lang;
use crate::utils::string;

pub const TEMPLATE_TOKEN: &str = "__template";
pub const STRIP_EXT: &str = ".txt";

static STRUCTURE_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/structure");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Common,
    Domain,
    Feature,
}

impl Part {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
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

        if let DirEntry::Dir(sub) = entry {
            entries.extend(walk_entries(sub));
        }
    }

    entries
}

pub fn render(
    content: &str,
    ver: &str,
    lang: Lang,
    project_name: &str,
    module_name: &str,
    vendoring_script: &str,
    template_name: Option<&str>,
) -> String {
    let mut out = content
        .replace("{{STRUCTURE_VERSION}}", ver)
        .replace("{{PROJECT_NAME}}", project_name)
        .replace("{{MODULE_NAME}}", module_name)
        .replace("{{LANGUAGE_NAME}}", lang.dir_name())
        .replace("{{LANGUAGE_EXTENSION}}", lang.ext())
        .replace("{{VENDORING_SCRIPT}}", vendoring_script);

    if let Some(name) = template_name {
        out = out
            .replace("{{TEMPLATE_NAME}}", name)
            .replace("{{TEMPLATE_NAME_PASCAL_CASE}}", &string::to_pascal_case(name));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::version;

    #[test]
    fn embeds_all_languages() {
        for lang in [
            Lang::Go,
            Lang::Python,
            Lang::TypeScript,
            Lang::NodeJS,
            Lang::Rust,
        ] {
            let dir = embedded_dir(version::STRUCTURE_VERSION, lang).expect("missing template dir");

            assert!(!walk_entries(dir).is_empty());
        }
    }

    #[test]
    fn renders_placeholders() {
        let out = render(
            "{{STRUCTURE_VERSION}}|{{PROJECT_NAME}}|{{MODULE_NAME}}|{{LANGUAGE_NAME}}|{{LANGUAGE_EXTENSION}}|{{TEMPLATE_NAME}}|{{TEMPLATE_NAME_PASCAL_CASE}}",
            version::STRUCTURE_VERSION,
            Lang::Go,
            "demo",
            "github.com/acme/demo",
            "",
            Some("user_order"),
        );

        assert_eq!(
            out,
            "v4|demo|github.com/acme/demo|go|.go|user_order|UserOrder"
        );
    }
}
