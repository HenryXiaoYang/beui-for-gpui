//! beUI's `use-inspection.ts`.

use crate::prelude::*;
use gpui::Entity;
use std::rc::Rc;

pub(crate) type OnActiveChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

struct State {
    requested: Option<SharedString>,
    open: bool,
}

/// Which category is inspected, and whether its tooltip shows.
#[derive(Clone)]
pub(crate) struct Inspection {
    pub active_index: Option<usize>,
    pub open: bool,
    requested: Option<SharedString>,
    controlled: bool,
    on_active_change: Option<OnActiveChange>,
    state: Entity<State>,
}

/// The inspected category is held by id and looked up on every render, so a category that leaves
/// the data clears the cursor instead of landing on a neighbour, and one that comes back can't
/// revive it.
pub(crate) fn use_inspection(
    ids: &[SharedString],
    active_id: Option<Option<SharedString>>,
    default_active_id: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    window: &mut Window,
    cx: &mut App,
) -> Inspection {
    let state = window.use_keyed_state("inspection", cx, |_, _| State {
        requested: default_active_id,
        open: false,
    });
    let controlled = active_id.is_some();
    let (requested, open) = state.update(cx, |state, _| {
        if state.requested.as_ref().is_some_and(|id| !ids.contains(id)) {
            state.requested = None;
        }
        (
            active_id.unwrap_or_else(|| state.requested.clone()),
            state.open,
        )
    });
    Inspection {
        active_index: requested
            .as_ref()
            .and_then(|requested| ids.iter().position(|id| id == requested)),
        open,
        requested,
        controlled,
        on_active_change,
        state,
    }
}

impl Inspection {
    /// Tells the owner only of a real change.
    pub fn set_active(&self, id: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let changed = if self.controlled {
            self.requested != id
        } else {
            self.state.update(cx, |state, cx| {
                let changed = state.requested != id;
                if changed {
                    state.requested = id.clone();
                    cx.notify();
                }
                changed
            })
        };
        if changed && let Some(on_active_change) = &self.on_active_change {
            on_active_change(id.as_ref(), window, cx);
        }
    }

    pub fn set_open(&self, open: bool, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if state.open != open {
                state.open = open;
                cx.notify();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};
    use std::cell::RefCell;

    struct Stage {
        ids: Vec<SharedString>,
        active: Option<Option<SharedString>>,
        reported: Rc<RefCell<Vec<Option<SharedString>>>>,
        now: Option<Inspection>,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let reported = self.reported.clone();
            let inspection = use_inspection(
                &self.ids,
                self.active.clone(),
                Some("b".into()),
                Some(Rc::new(move |id, _, _| {
                    reported.borrow_mut().push(id.cloned())
                })),
                window,
                cx,
            );
            self.now = Some(inspection);
            div()
        }
    }

    #[gpui::test]
    fn follows_ids_and_reports_changes_once(cx: &mut TestAppContext) {
        let reported = Rc::new(RefCell::new(Vec::new()));
        let log = reported.clone();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            ids: ["a", "b", "c"].map(SharedString::from).to_vec(),
            active: None,
            reported: log,
            now: None,
        });
        let now = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            stage.read_with(cx, |stage, _| stage.now.clone().unwrap())
        };
        assert_eq!(now(cx).active_index, Some(1));

        // Moving the data moves the index along; dropping the category clears it for good.
        let ids = |cx: &mut gpui::VisualTestContext, ids: &[&'static str]| {
            let ids = ids.iter().map(|id| SharedString::from(*id)).collect();
            stage.update(cx, |stage, cx| {
                stage.ids = ids;
                cx.notify();
            });
        };
        ids(cx, &["b", "c"]);
        assert_eq!(now(cx).active_index, Some(0));
        ids(cx, &["a", "c"]);
        assert_eq!(now(cx).active_index, None);
        ids(cx, &["a", "b", "c"]);
        assert_eq!(now(cx).active_index, None);
        assert!(reported.borrow().is_empty());

        for id in ["c", "c", "a"] {
            let inspection = now(cx);
            cx.update(|window, cx| {
                inspection.set_active(Some(id.into()), window, cx);
                inspection.set_active(Some(id.into()), window, cx);
            });
        }
        assert_eq!(now(cx).active_index, Some(0));
        assert_eq!(*reported.borrow(), [Some("c".into()), Some("a".into())]);

        // Controlled, it asks but doesn't move.
        stage.update(cx, |stage, cx| {
            stage.active = Some(None);
            cx.notify();
        });
        let inspection = now(cx);
        cx.update(|window, cx| {
            inspection.set_active(Some("b".into()), window, cx);
            inspection.set_open(true, cx);
        });
        let inspection = now(cx);
        assert_eq!((inspection.active_index, inspection.open), (None, true));
        assert_eq!(reported.borrow().last(), Some(&Some("b".into())));
    }
}
