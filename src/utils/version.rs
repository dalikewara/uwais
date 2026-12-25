pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const STRUCTURE_VERSION: &str = "v4";
pub const AVAILABLE_STRUCTURE_VERSIONS: &[&str] = &[STRUCTURE_VERSION];

pub fn resolve_structure_version(version: Option<&str>) -> Option<&str> {
    let ver = version.unwrap_or(STRUCTURE_VERSION).trim();

    AVAILABLE_STRUCTURE_VERSIONS.contains(&ver).then_some(ver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_structure_version() {
        assert_eq!(resolve_structure_version(None), Some(STRUCTURE_VERSION));
        assert_eq!(resolve_structure_version(Some("v4")), Some("v4"));
        assert_eq!(resolve_structure_version(Some("v99")), None);
    }
}
