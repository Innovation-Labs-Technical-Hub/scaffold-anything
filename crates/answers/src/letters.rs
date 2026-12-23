//! Latin letters with marks and the plain letters they are written with when
//! only ASCII is possible. Covers Vietnamese and the Western European
//! languages.

const LETTERS: &[(&str, &str)] = &[
    ("a", "àáảãạăằắẳẵặâầấẩẫậäåāą"),
    ("ae", "æ"),
    ("c", "çćč"),
    ("d", "đðď"),
    ("e", "èéẻẽẹêềếểễệëēęě"),
    ("i", "ìíỉĩịîïīı"),
    ("l", "ł"),
    ("n", "ñńň"),
    ("o", "òóỏõọôồốổỗộơờớởỡợöøō"),
    ("oe", "œ"),
    ("r", "ř"),
    ("s", "śš"),
    ("ss", "ß"),
    ("t", "ťþ"),
    ("u", "ùúủũụưừứửữựûüūů"),
    ("y", "ỳýỷỹỵÿ"),
    ("z", "źżž"),
];

/// The plain spelling of `letter`, a lowercase letter.
pub(crate) fn plain(letter: char) -> Option<&'static str> {
    LETTERS
        .iter()
        .find(|(_, marked)| marked.contains(letter))
        .map(|(plain, _)| *plain)
}

/// Whether `c` is a mark that joins the letter before it, as some systems
/// write accents.
pub(crate) fn is_combining_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}
