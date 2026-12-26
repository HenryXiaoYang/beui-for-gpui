use crate::{prelude::*, preview_rail::PreviewRailItem};

const TITLE_LENGTH: usize = 56;
const DESCRIPTION_LENGTH: usize = 88;

/// Who sent a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageFrom {
    User,
    Assistant,
}

/// What the rail of a [`MessageScroller`](super::MessageScroller) shows of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptEntry {
    from: Option<MessageFrom>,
    text: SharedString,
}

impl TranscriptEntry {
    pub fn new(from: MessageFrom, text: impl Into<SharedString>) -> Self {
        Self {
            from: Some(from),
            text: text.into(),
        }
    }

    /// Something that nobody said, such as a date between the messages.
    pub fn note(text: impl Into<SharedString>) -> Self {
        Self {
            from: None,
            text: text.into(),
        }
    }
}

/// The start of `text` with its white space collapsed, long enough to tell whether more than
/// `limit` characters follow.
fn collapse(text: &str, limit: usize) -> String {
    let mut collapsed = String::new();
    for word in text.split_whitespace() {
        if !collapsed.is_empty() {
            collapsed.push(' ');
        }
        collapsed.push_str(word);
        if collapsed.len() > limit * 4 {
            break;
        }
    }
    collapsed
}

/// Where to cut `text`, in bytes: after `limit` characters, or at the last space before if that is
/// near enough. `None` if it fits.
fn cut(text: &str, limit: usize) -> Option<usize> {
    let end = text.char_indices().nth(limit)?.0;
    let space = text[..end].rfind(' ');
    let near = |at: &usize| text[..*at].chars().count() as f32 > limit as f32 * 0.65;
    Some(space.filter(near).unwrap_or(end))
}

fn shorten(text: &str, limit: usize) -> String {
    match cut(text, limit) {
        Some(end) => format!("{}…", text[..end].trim()),
        None => text.into(),
    }
}

/// The title and the text under it: a message and its answer, or the rest of a long message.
fn describe(entry: &TranscriptEntry, answer: Option<&str>) -> (String, Option<String>) {
    let text = collapse(&entry.text, TITLE_LENGTH + DESCRIPTION_LENGTH);
    if text.is_empty() {
        return ("Message".into(), None);
    }
    let answer = answer.map(|answer| collapse(answer, DESCRIPTION_LENGTH));
    let (title, rest) = match cut(&text, TITLE_LENGTH) {
        None => (text, answer),
        Some(end) => {
            let title = format!("{}…", text[..end].trim());
            (title, answer.or_else(|| Some(text[end..].trim().into())))
        }
    };
    let rest = rest.filter(|rest| !rest.is_empty());
    (title, rest.map(|rest| shorten(&rest, DESCRIPTION_LENGTH)))
}

pub(super) fn rail_item(
    id: SharedString,
    index: usize,
    count: usize,
    transcript: &dyn Fn(usize) -> TranscriptEntry,
) -> PreviewRailItem {
    let entry = transcript(index);
    let answer = (entry.from == Some(MessageFrom::User))
        .then(|| {
            (index + 1..count)
                .map(transcript)
                .find(|entry| entry.from == Some(MessageFrom::Assistant))
        })
        .flatten();
    let sender = match entry.from {
        Some(MessageFrom::User) => "user",
        Some(MessageFrom::Assistant) => "assistant",
        None => "conversation",
    };
    let (title, description) = describe(&entry, answer.as_ref().map(|answer| &*answer.text));
    let item = PreviewRailItem::new(id, title)
        .aria_label(format!("Go to {sender} message {} of {count}", index + 1));
    match description {
        Some(description) => item.description(description),
        None => item,
    }
}

pub(super) fn card(item: &PreviewRailItem, _: &mut Window, cx: &mut App) -> gpui::Div {
    let theme = *cx.theme();
    crate::preview_rail::card_surface(cx)
        .h_20()
        .p_3()
        .type_xs()
        .child(
            div()
                .medium()
                .text_color(theme.card_foreground)
                .child(text(item.label().clone()).line_clamp(1)),
        )
        .when_some(item.description_text().cloned(), |this, description| {
            this.child(
                div()
                    .mt_1()
                    .text_color(theme.muted_foreground)
                    .child(text(description).line_clamp(2)),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> TranscriptEntry {
        TranscriptEntry::new(MessageFrom::User, SharedString::from(text.to_owned()))
    }

    #[test]
    fn a_short_message_is_described_by_its_answer() {
        let (title, rest) = describe(&user("What  first?\n"), Some("The smallest thing."));
        assert_eq!(title, "What first?");
        assert_eq!(rest.as_deref(), Some("The smallest thing."));
        assert_eq!(describe(&user("Hi"), None), ("Hi".into(), None));
        assert_eq!(describe(&user(" "), Some("x")), ("Message".into(), None));
    }

    #[test]
    fn a_long_message_is_cut_at_a_word_and_goes_on_below() {
        let long = "one two three four five six seven eight nine ten eleven twelve thirteen";
        let (title, rest) = describe(&user(long), None);
        assert_eq!(
            title,
            "one two three four five six seven eight nine ten eleven…"
        );
        assert_eq!(rest.as_deref(), Some("twelve thirteen"));
    }

    #[test]
    fn text_without_spaces_is_cut_between_characters() {
        let emoji = "é".repeat(200);
        let (title, rest) = describe(&user(&emoji), None);
        assert_eq!(title.chars().count(), TITLE_LENGTH + 1);
        assert_eq!(
            rest.map(|rest| rest.chars().count()),
            Some(DESCRIPTION_LENGTH + 1)
        );
    }
}
