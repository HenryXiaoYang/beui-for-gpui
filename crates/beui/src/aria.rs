use gpui::{StatefulInteractiveElement, accesskit::Node};

/// What GPUI has no `aria_*` method for.
pub trait AriaExt: StatefulInteractiveElement {
    /// Changes how assistive technology sees this element, which needs a `role`:
    /// `.aria(|node| node.set_tooltip("changed by hand"))`, `node.set_busy()` or `node.set_invalid(Invalid::True)`.
    /// Only the last call counts.
    fn aria(self, change: impl FnOnce(&mut Node) + 'static) -> Self {
        self.a11y_synthetic_children(|children| change(children.parent_node()))
    }
}

impl<T: StatefulInteractiveElement> AriaExt for T {}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use gpui::{Context, Render, Role, TestAppContext};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(text("silent"))
                .child(text("read aloud").id("words"))
                .child(text("announced").id("news").live())
                .child(
                    div()
                        .id("button")
                        .role(Role::Button)
                        .aria(|node| node.set_tooltip("changed by hand")),
                )
        }
    }

    #[gpui::test]
    fn assistive_technology_sees_it(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for seen in ["read aloud", "announced", "changed by hand"] {
            assert!(tree.contains(seen), "{seen} is missing in {tree}");
        }
        assert!(!tree.contains("silent"));

        let mut node = gpui::accesskit::Node::new(Role::Label);
        gpui::Element::write_a11y_info(&text("announced").id("news").live(), &mut node);
        assert_eq!(node.live(), Some(gpui::accesskit::Live::Polite));
    }
}
