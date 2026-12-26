//! Values and texts as a chart writes them.

use gpui::SharedString;
use std::rc::Rc;

/// Writes a value on an axis or in a readout.
pub(crate) type Format = Rc<dyn Fn(f64) -> SharedString>;

/// Puts values in the places of a text: `fill("{count} days", &[("count", "3")])`.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> SharedString {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let known = rest.find('}').and_then(|end| {
            let name = &rest[1..end];
            let (_, value) = values.iter().find(|(known, _)| *known == name)?;
            Some((end, value))
        });
        match known {
            Some((end, value)) => {
                out.push_str(value);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_places_stay() {
        assert_eq!(
            fill("{a} of {b}, {c} {", &[("a", "1"), ("b", "{a}")]),
            "1 of {a}, {c} {"
        );
    }
}
