use crate::text::text;
use gpui::{
    Div, ElementId, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    accesskit::{Live, Node, Role},
    div, px,
};

/// What GPUI has no `aria_*` method for.
pub trait AriaExt: StatefulInteractiveElement {
    /// Changes how assistive technology sees this element, which needs a `role`:
    /// `.aria(|node| node.set_disabled())`, `node.set_busy()` or `node.set_invalid(Invalid::True)`.
    /// Only the last call counts.
    fn aria(self, change: impl FnOnce(&mut Node) + 'static) -> Self {
        self.a11y_synthetic_children(|children| {
            let node = children.parent_node();
            change(node);
            #[cfg(test)]
            testing::note(node);
        })
    }

    /// `aria-disabled`: still there, but it can't be used. It is an [`aria`](Self::aria) call, too.
    fn aria_disabled(self, disabled: bool) -> Self {
        if disabled {
            self.aria(|node| node.set_disabled())
        } else {
            self
        }
    }

    /// Makes the element a text for assistive technology, which is read out when it appears and
    /// when it changes, as in `role="status"` or, with [`Live::Assertive`], `role="alert"`.
    ///
    /// Those roles alone announce nothing on macOS, and neither does an `aria_label`.
    fn announce(self, words: impl Into<SharedString>, live: Live) -> Self {
        let words = words.into();
        self.role(Role::Label).aria(move |node| {
            node.set_value(words.as_ref());
            node.set_live(live);
        })
    }
}

impl<T: StatefulInteractiveElement> AriaExt for T {}

/// Has an element read as one text, which is announced where the texts around it are.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn spoken<E: StatefulInteractiveElement>(
    element: E,
    words: impl Into<SharedString>,
) -> E {
    let (words, live) = (words.into(), crate::text::live());
    element.role(Role::Label).aria(move |node| {
        node.set_value(words.as_ref());
        if let Some(live) = live {
            node.set_live(live);
        }
    })
}

/// Words that nobody sees, and that assistive technology reads out when they change: what has just
/// happened, or the active row of a list whose text field keeps the focus. GPUI passes an
/// `aria_active_descendant` on only if the focus is around it.
// Only some components use it.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn announcement(id: impl Into<ElementId>, words: impl Into<SharedString>) -> Div {
    div()
        .absolute()
        .size(px(1.))
        .overflow_hidden()
        .opacity(0.)
        .child(text(words).nowrap().id(id).live())
}

/// What a screen reader finds in a window, for tests.
#[cfg(test)]
pub(crate) mod testing {
    use crate::prelude::*;
    use gpui::{
        Context, Render, TestAppContext, VisualTestContext,
        accesskit::{Live, Node},
        private::serde_json::{Value, from_str},
    };

    /// GPUI's own dump leaves these out, so they travel in a property that nothing else uses.
    pub(crate) fn note(node: &mut Node) {
        let mut notes = Vec::new();
        for (holds, note) in [
            (node.is_disabled(), "disabled"),
            (node.is_busy(), "busy"),
            (node.is_required(), "required"),
            (node.is_read_only(), "read-only"),
            (node.is_modal(), "modal"),
            (node.invalid().is_some(), "invalid"),
        ] {
            notes.extend(holds.then(|| note.to_owned()));
        }
        notes.extend(
            node.live()
                .filter(|live| *live != Live::Off)
                .map(|live| format!("{live:?}").to_lowercase()),
        );
        notes.extend(
            node.has_popup()
                .map(|kind| format!("opens {kind:?}").to_lowercase()),
        );
        notes.extend(
            node.aria_current()
                .map(|kind| format!("current {kind:?}").to_lowercase()),
        );
        if !notes.is_empty() {
            node.set_access_key(notes.join(" "));
        }
    }

    struct Page<F>(F);

    impl<E: IntoElement, F: Fn() -> E + 'static> Render for Page<F> {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child((self.0)())
        }
    }

    /// The [`tree`] of a window that shows only what `build` returns.
    pub(crate) fn read<E: IntoElement>(
        cx: &mut TestAppContext,
        build: impl Fn() -> E + 'static,
    ) -> String {
        cx.update(crate::init);
        tree(cx.add_window_view(|_, _| Page(build)).1)
    }

    /// Everything in the window, a line each, such as `  Button "Save" disabled` or
    /// `Label ="Saved" polite`. Names are quoted, values follow `=` and descriptions are in brackets.
    pub(crate) fn tree(cx: &mut VisualTestContext) -> String {
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let json = cx.update(|window, _| window.debug_a11y_tree_json());
        describe(&json.expect("a screen reader is connected"))
    }

    fn describe(json: &str) -> String {
        let json: Value = from_str(json).unwrap();
        let focus = match &json["active_descendant_focus"] {
            Value::Null => &json["gpui_focus"],
            active => active,
        };
        let mut lines = String::new();
        for child in children(&json["nodes"][json["root"].as_str().unwrap()]) {
            write(child, 0, &json["nodes"], focus, &mut lines);
        }
        lines
    }

    fn children(node: &Value) -> impl Iterator<Item = &Value> {
        node["children"].as_array().into_iter().flatten()
    }

    fn write(id: &Value, depth: usize, nodes: &Value, focus: &Value, lines: &mut String) {
        let node = &nodes[id.as_str().unwrap()];
        let aria = &node["aria"];
        lines.push_str(&"  ".repeat(depth));
        lines.push_str(aria["role"].as_str().unwrap());
        for (key, before, after) in [
            ("label", " \"", "\""),
            ("value", " =\"", "\""),
            ("description", " (", ")"),
            ("placeholder", " placeholder \"", "\""),
            ("keyboard_shortcut", " ", ""),
            ("access_key", " ", ""),
        ] {
            if let Some(text) = aria[key].as_str() {
                lines.push_str(&format!("{before}{text}{after}"));
            }
        }
        for (key, on, off) in [
            ("selected", " selected", " unselected"),
            ("expanded", " expanded", " collapsed"),
        ] {
            if let Some(holds) = aria[key].as_bool() {
                lines.push_str(if holds { on } else { off });
            }
        }
        match aria["toggled"].as_str() {
            Some("True") => lines.push_str(" on"),
            Some("False") => lines.push_str(" off"),
            Some(_) => lines.push_str(" mixed"),
            None => {}
        }
        if let Some(value) = aria["numeric_value"].as_f64() {
            lines.push_str(&format!(" {value}"));
        }
        if id == focus {
            lines.push_str(" focused");
        }
        lines.push('\n');
        for child in children(node) {
            write(child, depth + 1, nodes, focus, lines);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use gpui::{Role, TestAppContext, accesskit::Live};

    #[gpui::test]
    fn assistive_technology_sees_it(cx: &mut TestAppContext) {
        let tree = super::testing::read(cx, || {
            let button = div().id("button").role(Role::Button).aria_label("Save");
            div()
                .child(text("silent"))
                .child(text("read aloud").id("words"))
                .child(text("announced").id("news").live())
                .child(super::announcement("unseen", "heard"))
                .child(div().id("alert").announce("at once", Live::Assertive))
                .child(button.aria_disabled(true))
        });
        let expected = r#"
Label ="read aloud"
Label ="announced" polite
Label ="heard" polite
Label ="at once" assertive
Button "Save" disabled
"#;
        assert_eq!(tree, expected.trim_start());
    }
}
