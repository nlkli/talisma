use super::Comp;
use super::prelude::*;
use super::{PriceBar, State, TimeLine, utils::*};
use crate::actions;
use crate::models::ohlcvt::{Bar, OHLCVT, Row};

fn paint_plot(state: &State, b: Bounds<Pixels>, window: &mut Window) {
    let n = state.len();
    if n == 0 {
        return;
    }
    let range = state.price_range();

    for p in state.price_ticks() {
        window.paint_quad(fill(hline(b, price_y(p, range, b)), rgb(GRID)));
    }
    for i in state.time_ticks() {
        window.paint_quad(fill(vline(b, slot_center_x(i, n, b).round()), rgb(GRID)));
    }

    let body_w = (b.size.width / n as f32 * BODY_RATIO).max(px(1.0)).round();
    for (i, c) in state.visible().enumerate() {
        let color = bar_color(&c);
        let x = slot_center_x(i, n, b).round();
        let (high, low) = (price_y(c.h, range, b), price_y(c.l, range, b));
        let (open, close) = (price_y(c.o, range, b), price_y(c.c, range, b));

        window.paint_quad(fill(
            Bounds::new(
                point(x - px(WICK_WIDTH) / 2.0, high),
                size(px(WICK_WIDTH), (low - high).max(px(1.0))),
            ),
            color,
        ));
        window.paint_quad(fill(
            Bounds::new(
                point(x - body_w / 2.0, open.min(close)),
                size(body_w, (open - close).abs().max(px(1.0))),
            ),
            color,
        ));
    }
}

pub struct Chart {
    focus: FocusHandle,
    style: Option<StyleRefinement>,

    state: Entity<State>,
    time_line: Entity<TimeLine>,
    price_bar: Entity<PriceBar>,
}

impl Chart {
    pub fn new(data: OHLCVT, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|_| State::new(data));
        let time_line = cx.new(|cx| TimeLine::new(state.clone(), cx));
        let price_bar = cx.new(|cx| PriceBar::new(state.clone(), cx));
        cx.observe(&state, |_, _, cx| cx.notify()).detach();

        Self {
            focus: cx.focus_handle(),
            style: Some(StyleRefinement::default()),
            state,
            time_line,
            price_bar,
        }
    }
}

impl Comp for Chart {
    type Action = actions::Chart;

    impl_comp_focusable!();

    impl_comp_action!(|self, a, w, cx| match a {
        actions::Chart::Update => self
            .state
            .update(cx, |this, cx| this.set_data(OHLCVT::random_default(), cx)),
    });

    impl_comp_stylable!();
}

impl gpui::Focusable for Chart {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Chart {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.clone();

        let mut el = div()
            .flex()
            .size_full()
            .bg(rgb(BG))
            .on_scroll_wheel(cx.listener(|this, e: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(e.delta.pixel_delta(px(LINE_HEIGHT)).y);
                this.state
                    .update(cx, |v, cx| v.zoom(if dy > 0.0 { 1.1 } else { 0.9 }, cx));
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .child(
                        div().flex_1().w_full().child(
                            canvas(
                                |_, _, _| (),
                                move |b, _, window, cx| paint_plot(state.read(cx), b, window),
                            )
                            .size_full(),
                        ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(TIME_LINE_HEIGHT))
                            .child(self.time_line.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(PRICE_BAR_WIDTH))
                    .h_full()
                    .child(self.price_bar.clone()),
            );

        if let Some(ref style) = self.style {
            el.style().refine(style);
        }

        el
    }
}
