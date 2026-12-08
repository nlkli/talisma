use crate::actions;
use crate::comps::Comp;

use super::prelude::*;
use super::{State, utils::*};

pub struct PriceBar {
    focus: FocusHandle,
    style: Option<StyleRefinement>,

    state: Entity<State>,
}

impl PriceBar {
    pub fn new(state: Entity<State>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        Self {
            focus: cx.focus_handle(),
            style: Some(StyleRefinement::default()),
            state,
        }
    }
}

impl Comp for PriceBar {
    type Action = actions::NoAction;

    impl_comp_focusable!();

    impl_comp_action!(|self, a, w, cx| {});

    impl_comp_stylable!();
}

impl gpui::Focusable for PriceBar {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PriceBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.clone();

        let mut el = div().size_full().bg(rgb(BG)).child(
            canvas(
                |_, _, _| (),
                move |b, _, window, cx| {
                    window.paint_quad(fill(vline(b, b.origin.x), rgb(GRID)));

                    let (range, ticks, last) = {
                        let v = state.read(cx);
                        (v.price_range(), v.price_ticks(), v.last())
                    };

                    let label_x = b.origin.x + px(LABEL_PAD);
                    let centered = |y: Pixels| y - px(LINE_HEIGHT) / 2.0;

                    for p in ticks {
                        let line = shape(format!("{p:.2}"), TEXT, window);
                        let origin = point(label_x, centered(price_y(p, range, b)));
                        let _ = line.paint(origin, px(LINE_HEIGHT), window, cx);
                    }

                    if let Some(last) = last {
                        let y = price_y(last.c, range, b);
                        let tag = Bounds::new(
                            point(b.origin.x + px(1.0), centered(y) - px(TAG_PAD)),
                            size(b.size.width - px(1.0), px(LINE_HEIGHT + TAG_PAD * 2.0)),
                        );
                        window.paint_quad(fill(tag, bar_color(&last)));

                        let line = shape(format!("{:.2}", last.c), 0xffffff, window);
                        let _ =
                            line.paint(point(label_x, centered(y)), px(LINE_HEIGHT), window, cx);
                    }
                },
            )
            .size_full(),
        );

        // if let Some(ref style) = self.style {
        //     el.style().refine(style);
        // }

        el
    }
}
