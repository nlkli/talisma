use super::prelude::*;
use super::{Comp, State, utils::*};
use crate::actions;

pub struct TimeLine {
    focus: FocusHandle,
    style: Option<StyleRefinement>,

    state: Entity<State>,
}

impl TimeLine {
    pub fn new(state: Entity<State>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        Self {
            focus: cx.focus_handle(),
            style: Some(StyleRefinement::default()),
            state,
        }
    }
}

impl Comp for TimeLine {
    type Action = actions::NoAction;

    impl_comp_focusable!();

    impl_comp_action!(|self, a, w, cx| {});

    impl_comp_stylable!();
}

impl gpui::Focusable for TimeLine {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TimeLine {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.clone();

        let mut el = div().size_full().bg(rgb(BG)).child(
            canvas(
                |_, _, _| (),
                move |b, _, window, cx| {
                    window.paint_quad(fill(hline(b, b.origin.y), rgb(GRID)));

                    let labels: Vec<_> = {
                        let v = state.read(cx);
                        let n = v.len();
                        v.time_ticks()
                            .map(|i| {
                                (
                                    slot_center_x(i, n, b),
                                    shape(format_time(v.time(i)), TEXT, window),
                                )
                            })
                            .collect()
                    }; // borrow of cx ends here

                    for (x, line) in labels {
                        let origin = point(
                            x - line.width / 2.0,
                            b.origin.y + (b.size.height - px(LINE_HEIGHT)) / 2.0,
                        );
                        let _ = line.paint(origin, px(LINE_HEIGHT), window, cx);
                    }
                },
            )
            .size_full(),
        );

        if let Some(ref style) = self.style {
            el.style().refine(style);
        }

        el
    }
}
