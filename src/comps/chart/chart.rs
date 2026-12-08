use super::Comp;
use super::prelude::*;
use super::{PriceBar, State, TimeLine, utils::*};
use crate::actions;
use crate::comps::CandleKind;
use crate::comps::CandleStyle;
use crate::comps::DataViewMode;
use crate::comps::LineStyle;
use crate::models::ohlcvt::{Bar, F, OHLCVT};

fn paint_plot(state: &State, b: Bounds<Pixels>, window: &mut Window) {
    let n = state.len();
    if n == 0 {
        return;
    }
    let range = state.price_range();

    // сетка
    for p in state.price_ticks() {
        window.paint_quad(fill(hline(b, price_y(p, range, b)), rgb(GRID)));
    }
    for i in state.time_ticks() {
        window.paint_quad(fill(vline(b, slot_center_x(i, n, b).round()), rgb(GRID)));
    }

    let dv = state.style.data_view;
    let slot = f32::from(b.size.width) / n as f32;

    match dv.mode {
        DataViewMode::Candle => paint_candles(state, b, window, &dv.candle, slot, range),
        DataViewMode::Line => paint_line(state, b, window, &dv.line, range),
    }
}

fn paint_candles(
    state: &State,
    b: Bounds<Pixels>,
    window: &mut Window,
    st: &CandleStyle,
    slot: f32,
    range: (f64, f64),
) {
    let n = state.len();
    let body_w = slot * st.body_ratio;
    let wick_w = st.wick_width.min(body_w);
    let is_body_visible = body_w > wick_w;

    for (i, c) in state.visible().enumerate() {
        let x = f32::from(slot_center_x(i, n, b));
        let y = |p: f64| f32::from(price_y(p, range, b));
        let (high, low, open, close) = (y(c.h), y(c.l), y(c.o), y(c.c));
        let color: Hsla = bar_color(&c).into();

        let top = open.min(close);
        let body_h = (open - close).abs().max(1.0);
        let bottom = top + body_h;

        let is_up = c.c >= c.o;
        let hollow = is_body_visible
            && match st.kind {
                CandleKind::Filled => false,
                CandleKind::Hollow => true,
                CandleKind::HollowUp => is_up,
            }
            && body_w > st.border_width * 2.0
            && body_h > st.border_width * 2.0;

        let wick = |from: f32, to: f32, window: &mut Window| {
            if to > from {
                window.paint_quad(fill(
                    Bounds::new(
                        point(px(x - wick_w / 2.0), px(from)),
                        size(px(wick_w), px(to - from)),
                    ),
                    color,
                ));
            }
        };

        if hollow {
            wick(high, top, window);
            wick(bottom, low.max(bottom), window);
        } else {
            wick(high, low.max(high + 1.0), window);
        }

        if !is_body_visible {
            continue;
        }

        let body = Bounds::new(
            point(px(x - body_w / 2.0), px(top)),
            size(px(body_w), px(body_h)),
        );

        if hollow {
            window.paint_quad(quad(
                body,
                0.0,
                gpui::transparent_black(),
                px(st.border_width),
                color,
                BorderStyle::Solid,
            ));
        } else {
            window.paint_quad(fill(body, color));
        }
    }
}

fn paint_line(
    state: &State,
    b: Bounds<Pixels>,
    window: &mut Window,
    st: &LineStyle,
    range: (f64, f64),
) {
    let n = state.len();
    let mut pb = crate::models::line::Line {
        pattern: crate::models::line::LinePattern::Dotted,
        join: crate::models::line::LineJoin::Round,
        ..Default::default()
    }
    .path_builder();
    let mut iterator = state.visible();
    if let Some(c) = iterator.next() {
        let v = c[st.fild];
        let p = point(slot_center_x(0, n, b), price_y(v, range, b));
        pb.move_to(p);
    }
    for (i, c) in iterator.enumerate() {
        let v = c.field(st.fild);
        let p = point(slot_center_x(i, n, b), price_y(v, range, b));
        pb.line_to(p);
    }
    if let Ok(path) = pb.build() {
        window.paint_path(path, Color::YELLOW);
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
        actions::Chart::Update => self.state.update(cx, |this, cx| this
            .set_data(OHLCVT::write_random_default(OHLCVT::zeros(20000)), cx)),
    });

    impl_comp_stylable!();
}

impl gpui::Focusable for Chart {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Chart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                                {
                                    let state = state.clone();
                                    move |b, w, cx| {
                                        state.update(cx, |s, _cx| s.update_chart_bounds(b, w));
                                    }
                                },
                                {
                                    let state = state.clone();
                                    move |b, _, w, cx| {
                                        paint_plot(state.read(cx), b, w);
                                    }
                                },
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
