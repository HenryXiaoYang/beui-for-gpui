use crate::{Transform, prelude::*};

/// Content that opens with a clip, a fade and a short drop, never an animated height. It takes its
/// height as soon as it opens and gives it up only once it has closed.
///
/// Closed content isn't rendered, unless it is [kept](Self::keep), so nothing in it can be reached.
#[derive(IntoElement)]
pub(crate) struct Disclosure {
    id: ElementId,
    open: bool,
    height: Option<Pixels>,
    label: Option<SharedString>,
    keep: bool,
    child: Option<AnyElement>,
}

impl Disclosure {
    pub(crate) fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            height: None,
            label: None,
            keep: false,
            child: None,
        }
    }

    /// Its height while open, instead of its content's.
    pub(crate) fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Makes it a region with this name for assistive technology.
    pub(crate) fn region(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Lays closed content out unseen, for what moves as it first appears: that is over then.
    pub(crate) fn keep(mut self) -> Self {
        self.keep = true;
        self
    }

    pub(crate) fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            height,
            label,
            keep,
            child,
        } = self;
        let transition = match (motion::reduced_motion(cx), open) {
            (true, _) => Transition::NONE,
            (false, true) => Transition::tween(0.22, Ease::OUT),
            (false, false) => Transition::tween(0.14, Ease::OUT),
        };
        let shown = window.with_id(id.clone(), |window| {
            animated("shown", f32::from(u8::from(open)), transition, window, cx)
        });
        if shown <= 0. && !open {
            let hidden = div().h_0().overflow_hidden().invisible();
            return hidden
                .when(keep, |this| this.child(div().id(id).children(child)))
                .into_any_element();
        }
        let content = div()
            .id(id)
            .relative()
            .overflow_hidden()
            .when_some(height, |this, height| this.h(height))
            .when_some(label, |this, label| {
                this.role(gpui::Role::Region).aria_label(label)
            })
            .children(child)
            .when(!open, |this| this.child(div().cover().occlude()));
        let content = effect(content)
            .opacity(shown)
            .transform(Transform::new().translate(0., -4. * (1. - shown)));
        if shown < 1. {
            let visible = div().w_full().h(gpui::relative(shown)).bg(gpui::black());
            content.mask(div().size_full().child(visible))
        } else {
            content
        }
        .into_any_element()
    }
}
