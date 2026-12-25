use crate::core::lang::Lang;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Update,
    UpdaterTask,
    UpdaterTaskClearance,
    Generate {
        lang: Lang,
        version: Option<String>,
    },
    Add {
        part: String,
        names: Vec<String>,
        version: Option<String>,
    },
    Import {
        part: String,
        names: Vec<String>,
        source: String,
        version: Option<String>,
    },
    Unknown,
}

impl Command {
    pub fn parse(args: &[String]) -> Self {
        let trimmed: Vec<&str> = args.iter().map(|s| s.trim()).collect();

        match trimmed.as_slice() {
            [] | [""] | ["help"] => Self::Help,
            ["version"] => Self::Version,
            ["update"] => Self::Update,
            ["--updater-task"] => Self::UpdaterTask,
            ["--updater-task-clearance"] => Self::UpdaterTaskClearance,

            [lang] => Lang::from_name(lang)
                .map(|lang| Self::Generate {
                    lang,
                    version: None,
                })
                .unwrap_or(Self::Unknown),

            [lang, ver] if !ver.is_empty() => Lang::from_name(lang)
                .map(|lang| Self::Generate {
                    lang,
                    version: Some((*ver).to_string()),
                })
                .unwrap_or(Self::Unknown),

            ["add", part, names] if !part.is_empty() => parse_add(part, names, None),

            ["add", part, names, ver] if !part.is_empty() && !ver.is_empty() => {
                parse_add(part, names, Some(ver))
            }

            ["import", part, names, source] if !part.is_empty() && !source.is_empty() => {
                parse_import(part, names, source, None)
            }

            ["import", part, names, source, ver]
                if !part.is_empty() && !source.is_empty() && !ver.is_empty() =>
            {
                parse_import(part, names, source, Some(ver))
            }

            _ => Self::Unknown,
        }
    }
}

fn parse_add(part: &str, names: &str, version: Option<&str>) -> Command {
    let list = split_csv(names);

    if list.is_empty() {
        return Command::Unknown;
    }

    Command::Add {
        part: part.into(),
        names: list,
        version: version.map(String::from),
    }
}

fn parse_import(part: &str, names: &str, source: &str, version: Option<&str>) -> Command {
    let list = split_csv(names);

    if list.is_empty() {
        return Command::Unknown;
    }

    Command::Import {
        part: part.into(),
        names: list,
        source: source.into(),
        version: version.map(String::from),
    }
}

fn split_csv(input: &str) -> Vec<String> {
    input
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parses_commands() {
        assert_eq!(Command::parse(&args(&[])), Command::Help);
        assert_eq!(Command::parse(&args(&["version"])), Command::Version);
        assert_eq!(Command::parse(&args(&["update"])), Command::Update);

        assert_eq!(
            Command::parse(&args(&["go", "v4"])),
            Command::Generate {
                lang: Lang::Go,
                version: Some("v4".into()),
            }
        );

        assert_eq!(
            Command::parse(&args(&["add", "feature", "user, order"])),
            Command::Add {
                part: "feature".into(),
                names: vec!["user".into(), "order".into()],
                version: None,
            }
        );

        assert_eq!(
            Command::parse(&args(&["add", "feature", "user", "v4"])),
            Command::Add {
                part: "feature".into(),
                names: vec!["user".into()],
                version: Some("v4".into()),
            }
        );

        assert_eq!(
            Command::parse(&args(&["import", "common", "resp", "./src_proj"])),
            Command::Import {
                part: "common".into(),
                names: vec!["resp".into()],
                source: "./src_proj".into(),
                version: None,
            }
        );

        assert_eq!(
            Command::parse(&args(&["import", "common", "resp", "./src_proj", "v4"])),
            Command::Import {
                part: "common".into(),
                names: vec!["resp".into()],
                source: "./src_proj".into(),
                version: Some("v4".into()),
            }
        );

        assert_eq!(Command::parse(&args(&["bad"])), Command::Unknown);
    }
}
