//! Where things go in a generated project.

/// The directory of the libraries of one ecosystem. `area` is `core` or
/// `utils`.
///
/// This is the only place that decides whether libraries sit under their
/// ecosystem: they always do, also in a project with a single one.
#[must_use]
pub fn library_root(area: &str, ecosystem: &str) -> String {
    format!("libs/{area}/{ecosystem}")
}

/// Fills in the placement root of a module.
pub(crate) fn fill_root(root: &str, ecosystem: Option<&str>, service: Option<&str>) -> String {
    let ecosystem = ecosystem.unwrap_or_default();
    root.replace("{libs_core}", &library_root("core", ecosystem))
        .replace("{libs_utils}", &library_root("utils", ecosystem))
        .replace("{service}", service.unwrap_or_default())
}
