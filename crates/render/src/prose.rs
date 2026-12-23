//! Which parts of a file are read by people and not by programs.

const EXTENSIONS: &[&str] = &["md", "txt"];
const NAMES: &[&str] = &["LICENSE", "NOTICE", "COPYING"];

/// The byte offset where the prose of a file starts, or `None` when a
/// program parses the whole file. Front matter is parsed by programs.
pub(crate) fn start(path: &str, text: &str) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    if !NAMES.contains(&name) && !extension.is_some_and(|e| EXTENSIONS.contains(&e)) {
        return None;
    }
    let Some(front) = text.strip_prefix("---\n") else {
        return Some(0);
    };
    let end = front.find("\n---").map_or(text.len(), |end| end + 8);
    Some(end)
}
