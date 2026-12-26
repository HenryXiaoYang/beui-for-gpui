//! Where a line may be broken, as Chromium does it: by Unicode's rules, but with a table of its own
//! between ASCII characters. Paths and addresses, for example, stay in one piece.

mod table;

/// The byte offsets at which `text` may or, with `true`, must go on in a new line.
pub(crate) fn opportunities(text: &str) -> Vec<(usize, bool)> {
    let mut unicode = unicode_linebreak::linebreaks(text).peekable();
    let mut found = Vec::new();
    // The two characters before the offset.
    let (mut before, mut last) = ('\0', '\0');
    for (at, next) in text.char_indices() {
        let kind = unicode.next_if(|(offset, _)| *offset == at);
        let breaks = match (column(last), column(next)) {
            (Some(_), Some(_)) if last == '-' && next.is_ascii_digit() => {
                before.is_ascii_alphanumeric()
            }
            (Some(row), Some(column)) => table::ASCII[row] >> column & 1 == 1,
            _ => kind.is_some(),
        };
        if breaks && at > 0 {
            let must =
                kind.is_some_and(|(_, k)| k == unicode_linebreak::BreakOpportunity::Mandatory);
            found.push((at, must));
        }
        (before, last) = (last, next);
    }
    found
}

fn column(c: char) -> Option<usize> {
    ('!'..='~').contains(&c).then(|| c as usize - '!' as usize)
}

#[cfg(test)]
mod tests {
    #[test]
    fn breaks_where_chromium_does() {
        let pieces = |text: &str| {
            let mut ends: Vec<_> = super::opportunities(text)
                .iter()
                .map(|(at, _)| *at)
                .collect();
            ends.push(text.len());
            let mut start = 0;
            let cut = ends
                .into_iter()
                .map(|end| text[std::mem::replace(&mut start, end)..end].to_string());
            cut.collect::<Vec<_>>().join("|")
        };
        assert_eq!(pieces("src/too/long.rs?a=b"), "src/too/long.rs?|a=b");
        assert_eq!(
            pieces("well-known f(x) a-1 -1"),
            "well-|known |f(x) |a-|1 |-1"
        );
        assert_eq!(pieces("a --coverage --1"), "a |-|-|coverage |-|-1");
        assert_eq!(pieces("一二 three,four"), "一|二 |three,four");
        assert_eq!(pieces("one\ntwo"), "one\n|two");
        assert_eq!(super::opportunities("one\ntwo"), [(4, true)]);
        assert_eq!(super::opportunities(""), []);
    }
}
