pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const STRUCTURE_VERSION: &str = "v4";
pub const AVAILABLE_STRUCTURE_VERSIONS: &[&str] = &[STRUCTURE_VERSION];

pub fn resolve_structure_version(version: Option<&str>) -> Option<&str> {
    let resolved = version.unwrap_or(STRUCTURE_VERSION).trim();

    AVAILABLE_STRUCTURE_VERSIONS
        .contains(&resolved)
        .then_some(resolved)
}
