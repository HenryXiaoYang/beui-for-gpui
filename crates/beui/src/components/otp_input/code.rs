//! The digits of a code and where the next one goes.

/// A fixed row of slots, so that a cleared one in the middle stays a hole instead of pulling the
/// digits after it to the left.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Code {
    pub slots: Vec<Option<char>>,
    pub active: usize,
}

impl Code {
    pub fn new(text: &str, length: usize) -> Self {
        let mut code = Self {
            slots: vec![None; length],
            active: 0,
        };
        code.fill(text);
        code
    }

    /// Replaces every slot, filling from the start.
    pub fn fill(&mut self, text: &str) {
        let mut digits = digits(text);
        self.slots.fill_with(|| digits.next());
    }

    /// Fills forward from the active slot. Returns whether there was a digit to insert.
    pub fn insert(&mut self, text: &str) -> bool {
        let mut at = self.active;
        for (slot, digit) in self.slots[at..].iter_mut().zip(digits(text)) {
            *slot = Some(digit);
            at += 1;
        }
        let any = at > self.active;
        self.go_to(at);
        any
    }

    /// Clears the active slot, or the one before it if that is empty already. Returns whether
    /// there was a slot to clear.
    pub fn backspace(&mut self) -> bool {
        if self.active().is_none() {
            if self.active == 0 {
                return false;
            }
            self.active -= 1;
        }
        self.delete();
        true
    }

    pub fn delete(&mut self) {
        if let Some(slot) = self.slots.get_mut(self.active) {
            *slot = None;
        }
    }

    pub fn go_to(&mut self, at: usize) {
        self.active = at.min(self.slots.len().saturating_sub(1));
    }

    /// Goes to a pressed slot, but not past the first empty one.
    pub fn press(&mut self, at: usize) {
        let empty = self.slots.iter().position(Option::is_none);
        self.go_to(empty.map_or(at, |empty| at.min(empty)));
    }

    pub fn active(&self) -> Option<char> {
        self.slots.get(self.active).copied().flatten()
    }

    pub fn entered(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    pub fn is_complete(&self) -> bool {
        self.entered() == self.slots.len()
    }

    pub fn text(&self) -> String {
        self.slots.iter().flatten().collect()
    }
}

pub(super) fn digits(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().filter_map(digit)
}

/// The digit that `c` is, also as Japanese and Chinese input methods write it.
pub(super) fn digit(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        '０'..='９' => char::from_digit(c as u32 - '０' as u32, 10),
        _ => None,
    }
}

/// The slot at `x` in a row of them. A gap belongs to the slot after it.
pub(super) fn slot_at(x: f32, width: f32, gap: f32, length: usize) -> usize {
    (0..length)
        .find(|&i| x < i as f32 * (width + gap) + width)
        .unwrap_or(length.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(code: &Code) -> String {
        code.slots.iter().map(|c| c.unwrap_or('_')).collect()
    }

    #[test]
    fn digits_overwrite_and_move_on() {
        let mut code = Code::new("", 4);
        assert!(code.insert("1"));
        assert!(code.insert("2"));
        assert_eq!((shown(&code).as_str(), code.active), ("12__", 2));
        code.go_to(0);
        code.insert("9");
        assert_eq!((shown(&code).as_str(), code.active), ("92__", 1));
        assert!(!code.insert("x"));
    }

    #[test]
    fn a_pasted_code_fills_forward_and_drops_the_rest() {
        let mut code = Code::new("1", 4);
        code.go_to(1);
        assert!(code.insert("23-45 67"));
        assert_eq!((shown(&code).as_str(), code.active), ("1234", 3));
        assert_eq!(Code::new(" １２３-4٤", 4).text(), "1234");
        assert!(code.is_complete());
    }

    #[test]
    fn backspace_clears_in_place_and_then_steps_back() {
        let mut code = Code::new("1234", 4);
        code.go_to(1);
        assert!(code.backspace());
        assert_eq!((shown(&code).as_str(), code.active), ("1_34", 1));
        assert!(code.backspace());
        assert_eq!((shown(&code).as_str(), code.active), ("__34", 0));
        assert!(!code.backspace());
        assert_eq!(code.text(), "34");
    }

    #[test]
    fn a_press_stops_at_the_first_empty_slot() {
        let mut code = Code::new("12", 4);
        code.press(3);
        assert_eq!(code.active, 2);
        code.press(0);
        assert_eq!(code.active, 0);
        let mut full = Code::new("1234", 4);
        full.press(3);
        assert_eq!(full.active, 3);
    }

    #[test]
    fn presses_find_their_slot() {
        for (x, slot) in [(-5., 0), (47., 0), (48., 1), (60., 1), (500., 5)] {
            assert_eq!(slot_at(x, 48., 8., 6), slot, "at {x}");
        }
    }

    #[test]
    fn no_slots_is_harmless() {
        let mut code = Code::new("12", 0);
        assert!(!code.insert("1") && !code.backspace());
        code.delete();
        code.press(3);
        assert_eq!(code.active, 0);
    }
}
