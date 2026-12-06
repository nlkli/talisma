use super::Comp;
use super::prelude::*;
use crate::actions;
use crate::models::ohlcvt::{Bar, OHLCVT, Row};
use std::sync::Arc;

use gpui::Rgba;

const BG: u32 = 0x131722;
const GRID: u32 = 0x2a2e39;
const TEXT: u32 = 0xd1d4dc;
const UP: u32 = 0x26a69a;
const DOWN: u32 = 0xef5350;

const VISIBLE_CANDLES: usize = 120;
const BODY_RATIO: f32 = 0.7;
const WICK_WIDTH: f32 = 1.0;
const PRICE_PADDING: f64 = 0.08;
const PRICE_TICKS: f64 = 8.0;
const TIME_LABELS: usize = 8;

const PRICE_BAR_WIDTH: f32 = 72.0;
const TIME_LINE_HEIGHT: f32 = 28.0;
const FONT_SIZE: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;
const LABEL_PAD: f32 = 8.0;
const TAG_PAD: f32 = 2.0;

fn bar_color(b: &Bar) -> Rgba {
    rgb(if b.c >= b.o { UP } else { DOWN })
}

pub struct State {
    data: OHLCVT,
    visible: usize,
    offset: usize,
}

impl State {
    pub fn new(data: OHLCVT) -> Self {
        Self {
            data,
            visible: VISIBLE_CANDLES,
            offset: 0,
        }
    }

    fn end(&self) -> usize {
        self.data.len() - self.offset
    }

    fn start(&self) -> usize {
        self.end().saturating_sub(self.visible)
    }

    fn len(&self) -> usize {
        self.end() - self.start()
    }

    fn visible(&self) -> impl Iterator<Item = Bar> + '_ {
        (self.start()..self.end()).filter_map(|i| self.data.bar(i))
    }

    fn last(&self) -> Option<Bar> {
        self.end().checked_sub(1).and_then(|i| self.data.bar(i))
    }

    fn time(&self, i: usize) -> f64 {
        self.data.row(Row::T)[self.start() + i]
    }

    fn price_range(&self) -> (f64, f64) {
        let (lo, hi) = self.data.lh_range(self.start()..self.end());
        let pad = ((hi - lo) * PRICE_PADDING).max(f64::EPSILON);
        (lo - pad, hi + pad)
    }

    fn price_ticks(&self) -> Vec<f64> {
        let (lo, hi) = self.price_range();
        let step = nice_step((hi - lo) / PRICE_TICKS);
        let first = (lo / step).ceil() as i64;
        let last = (hi / step).floor() as i64;
        (first..=last).map(|i| i as f64 * step).collect()
    }

    fn time_ticks(&self) -> impl Iterator<Item = usize> {
        let n = self.len();
        let step = (n / TIME_LABELS).max(1);
        (step / 2..n).step_by(step)
    }

    pub fn set_data(&mut self, data: OHLCVT, cx: &mut Context<Self>) {
        self.data = data;
        self.offset = self.offset.min(self.data.len().saturating_sub(1));
        cx.notify();
    }

    pub fn push_bar(&mut self, bar: Bar, cx: &mut Context<Self>) {
        self.data.push(bar);
        self.offset += 1;
        cx.notify();
    }

    pub fn update_last_bar(&mut self, bar: Bar, cx: &mut Context<Self>) {
        self.data.set_last(bar);
        cx.notify();
    }

    /// Positive `bars` moves back in time, negative moves toward the latest bar.
    pub fn scroll(&mut self, bars: isize, cx: &mut Context<Self>) {
        let max = self.data.len().saturating_sub(1);
        self.offset = self.offset.saturating_add_signed(bars).min(max);
        cx.notify();
    }

    pub fn zoom(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.visible = ((self.visible as f32 * factor).round() as usize).clamp(10, 5_000);
        cx.notify();
    }
}

fn nice_step(raw: f64) -> f64 {
    let base = 10f64.powf(raw.log10().floor());
    let f = raw / base;
    let m = match f {
        f if f <= 1.0 => 1.0,
        f if f <= 2.0 => 2.0,
        f if f <= 5.0 => 5.0,
        _ => 10.0,
    };
    m * base
}

fn price_y(price: f64, range: (f64, f64), b: Bounds<Pixels>) -> Pixels {
    let t = ((range.1 - price) / (range.1 - range.0)) as f32;
    (b.origin.y + b.size.height * t).round()
}

fn slot_center_x(i: usize, n: usize, b: Bounds<Pixels>) -> Pixels {
    b.origin.x + b.size.width / n as f32 * (i as f32 + 0.5)
}

fn hline(b: Bounds<Pixels>, y: Pixels) -> Bounds<Pixels> {
    Bounds::new(point(b.origin.x, y), size(b.size.width, px(1.0)))
}

fn vline(b: Bounds<Pixels>, x: Pixels) -> Bounds<Pixels> {
    Bounds::new(point(x, b.origin.y), size(px(1.0), b.size.height))
}

fn shape(text: String, color: u32, window: &mut Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.into(), px(FONT_SIZE), &[run], None)
}

fn format_time(ms: f64) -> String {
    let s = (ms as i64 / 1000).rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, s % 3600 / 60)
}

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
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.clone();

        let mut el = div().size_full().bg(rgb(BG)).child(
            canvas(
                |_, _, _| (),
                move |b, _, window, cx| {
                    window.paint_quad(fill(vline(b, b.origin.x), rgb(GRID)));

                    // Copy out everything we need; the immutable borrow of `cx` ends with this block.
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

        if let Some(ref style) = self.style {
            el.style().refine(style);
        }

        el
    }
}

// use super::Comp;
// use super::prelude::*;
// use crate::actions;
//
// pub struct Chart {
//     focus: FocusHandle,
//     style: Option<StyleRefinement>,
//
//     time_line: Entity<TimeLine>,
//     price_bar: Entity<PriceBar>,
// }
//
// impl Chart {
//     pub fn new(cx: &mut Context<Self>) -> Self {
//         let time_line = cx.new(TimeLine::new);
//         let price_bar = cx.new(PriceBar::new);
//
//         Self {
//             focus: cx.focus_handle(),
//             style: Some(StyleRefinement::default()),
//
//             time_line,
//             price_bar,
//         }
//     }
// }
//
// impl Comp for Chart {
//     type Action = actions::NoAction;
//
//     impl_comp_focusable!();
//
//     impl_comp_action!(|self, a, w, cx| {});
//
//     impl_comp_stylable!();
// }
//
// impl gpui::Focusable for Chart {
//     fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
//         self.focus.clone()
//     }
// }
//
// impl Render for Chart {
//     fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//         let mut el = div();
//
//         if let Some(ref style) = self.style {
//             el.style().refine(style);
//         }
//
//         el
//     }
// }
//
// pub struct TimeLine {
//     focus: FocusHandle,
//     style: Option<StyleRefinement>,
// }
//
// impl TimeLine {
//     pub fn new(cx: &mut Context<Self>) -> Self {
//         Self {
//             focus: cx.focus_handle(),
//             style: Some(StyleRefinement::default()),
//         }
//     }
// }
//
// impl Comp for TimeLine {
//     type Action = actions::NoAction;
//
//     impl_comp_focusable!();
//
//     impl_comp_action!(|self, a, w, cx| {});
//
//     impl_comp_stylable!();
// }
//
// impl gpui::Focusable for TimeLine {
//     fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
//         self.focus.clone()
//     }
// }
//
// impl Render for TimeLine {
//     fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//         let mut el = div();
//
//         if let Some(ref style) = self.style {
//             el.style().refine(style);
//         }
//
//         el
//     }
// }
//
// pub struct PriceBar {
//     focus: FocusHandle,
//     style: Option<StyleRefinement>,
// }
//
// impl PriceBar {
//     pub fn new(cx: &mut Context<Self>) -> Self {
//         Self {
//             focus: cx.focus_handle(),
//             style: Some(StyleRefinement::default()),
//         }
//     }
// }
//
// impl Comp for PriceBar {
//     type Action = actions::NoAction;
//
//     impl_comp_focusable!();
//
//     impl_comp_action!(|self, a, w, cx| {});
//
//     impl_comp_stylable!();
// }
//
// impl gpui::Focusable for PriceBar {
//     fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
//         self.focus.clone()
//     }
// }
//
// impl Render for PriceBar {
//     fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//         let mut el = div();
//
//         if let Some(ref style) = self.style {
//             el.style().refine(style);
//         }
//
//         el
//     }
// }
