//! Text in the order a browser's `localeCompare` puts it, near enough.

/// ASCII's marks in their order.
const MARKS: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

/// What other letters count as.
const LETTERS: [(&str, &str); 37] = [
    ("a", "àáâãäåāăąǎǟǡǻȁȃȧḁạảấầẩẫậắằẳẵặª"),
    ("b", "ḃḅḇƀ"),
    ("c", "çćĉċčḉ"),
    ("d", "ďḋḍḏḑḓđð"),
    ("e", "èéêëēĕėęěȅȇȩḕḗḙḛḝẹẻẽếềểễệ"),
    ("f", "ḟ"),
    ("g", "ĝğġģǧǵḡ"),
    ("h", "ĥȟḣḥḧḩḫẖħ"),
    ("i", "ìíîïĩīĭįǐȉȋḭḯỉịı"),
    ("j", "ĵǰ"),
    ("k", "ķǩḱḳḵ"),
    ("l", "ĺļľḷḹḻḽłŀ"),
    ("m", "ḿṁṃ"),
    ("n", "ñńņňǹṅṇṉṋ"),
    ("o", "òóôõöōŏőơǒǫǭȍȏȫȭȯȱṍṏṑṓọỏốồổỗộớờởỡợøǿº"),
    ("p", "ṕṗ"),
    ("r", "ŕŗřȑȓṙṛṝṟ"),
    ("s", "śŝşšșṡṣṥṧṩ"),
    ("t", "ţťțṫṭṯṱẗŧ"),
    ("u", "ùúûüũūŭůűųưǔǖǘǚǜȕȗṳṵṷṹṻụủứừửữự"),
    ("v", "ṽṿ"),
    ("w", "ŵẁẃẅẇẉẘ"),
    ("x", "ẋẍ"),
    ("y", "ýÿŷȳẏẙỳỵỷỹ"),
    ("z", "źżžẑẓẕ"),
    ("ae", "æǣǽ"),
    ("oe", "œ"),
    ("ss", "ß"),
    ("α", "ά"),
    ("ε", "έ"),
    ("η", "ή"),
    ("ι", "ίϊΐ"),
    ("ο", "ό"),
    ("υ", "ύϋΰ"),
    ("ω", "ώ"),
    ("σ", "ς"),
    ("е", "ё"),
];

/// Sorts as `text` does: marks, then digits, then letters. Only between words that are otherwise
/// the same do accents count, and last of all case, with lower case first.
// shortcut: languages with an order of their own, such as Swedish with ä after z, need a collation crate.
pub(super) fn key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    let (mut accents, mut capitals) = (false, false);
    for c in text.chars() {
        capitals |= c.is_uppercase();
        for c in c.to_lowercase() {
            match c {
                'a'..='z' | '0'..='9' => key.push(c),
                // Marks sort below the digits, and spaces below other marks.
                '\0'..='\x7f' => {
                    let mark = MARKS.bytes().position(|mark| mark == c as u8);
                    key.push(char::from(mark.map_or(1, |mark| mark as u8 + 2)));
                }
                // An accent on its own, as in the names of files on a Mac.
                '\u{300}'..='\u{36f}' => accents = true,
                _ => match LETTERS.iter().find(|(_, letters)| letters.contains(c)) {
                    Some((base, _)) => {
                        accents = true;
                        key.push_str(base);
                    }
                    None if c.is_alphanumeric() => key.push(c),
                    None => key.extend(['/', c]),
                },
            }
        }
    }
    // What is only looked at when everything before is the same.
    if accents || capitals {
        key.push('\0');
    }
    if accents {
        key.extend(text.chars().flat_map(char::to_lowercase));
    }
    if capitals {
        key.push('\0');
        key.extend(
            text.chars()
                .map(|c| if c.is_uppercase() { '1' } else { '0' }),
        );
    }
    key
}

#[cfg(test)]
mod tests {
    use super::key;

    /// The expected order is `words.sort((a, b) => a.localeCompare(b))` in Chrome.
    #[test]
    fn words_sort_as_in_a_browser() {
        let browser = [
            "",
            " x",
            "_id",
            "-1",
            "(a)",
            "$5",
            "€5",
            "10",
            "2",
            "a",
            "a b",
            "A-1",
            "aB",
            "Ab",
            "ab c",
            "abc",
            "Ångström",
            "ava",
            "Ava",
            "Åva",
            "cafe",
            "Cafe",
            "café",
            "cafés",
            "ñandú",
            "nz",
            "strasse",
            "straße",
            "z",
            "Zoë",
            "zz",
            "ёж",
            "Ёлка",
            "жук",
            "яблоко",
            "日本",
        ];
        let mut sorted = browser;
        sorted.reverse();
        sorted.sort_by_key(|word| key(word));
        assert_eq!(sorted, browser);
        // As some keyboards and file systems write it.
        assert!(key("cafe\u{301}") > key("cafe") && key("cafe\u{301}") < key("cafes"));
    }
}
