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
        let trimmed: Vec<&str> = args.iter().map(|arg| arg.trim()).collect();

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

            [lang, version] if !version.is_empty() => Lang::from_name(lang)
                .map(|lang| Self::Generate {
                    lang,
                    version: Some((*version).to_string()),
                })
                .unwrap_or(Self::Unknown),

            ["add", part, names] if !part.is_empty() => parse_add(part, names, None),

            ["add", part, names, version] if !part.is_empty() && !version.is_empty() => {
                parse_add(part, names, Some(version))
            }

            ["import", part, names, source] if !part.is_empty() && !source.is_empty() => {
                parse_import(part, names, source, None)
            }

            ["import", part, names, source, version]
                if !part.is_empty() && !source.is_empty() && !version.is_empty() =>
            {
                parse_import(part, names, source, Some(version))
            }

            _ => Self::Unknown,
        }
    }
}

fn parse_add(part: &str, names: &str, version: Option<&str>) -> Command {
    let name_list = split_csv(names);

    if name_list.is_empty() {
        return Command::Unknown;
    }

    Command::Add {
        part: part.into(),
        names: name_list,
        version: version.map(String::from),
    }
}

fn parse_import(part: &str, names: &str, source: &str, version: Option<&str>) -> Command {
    let name_list = split_csv(names);

    if name_list.is_empty() {
        return Command::Unknown;
    }

    Command::Import {
        part: part.into(),
        names: name_list,
        source: source.into(),
        version: version.map(String::from),
    }
}

fn split_csv(input: &str) -> Vec<String> {
    input
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(String::from)
        .collect()
}
