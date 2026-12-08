use super::prelude::*;
use super::utils::*;
use crate::models::ohlcvt::{Bar, F, OHLCVT};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CandleKind {
    Filled,
    Hollow,
    HollowUp,
}

#[derive(Clone, Copy, Debug)]
pub struct CandleStyle {
    pub kind: CandleKind,
    pub body_ratio: f32,
    pub wick_width: f32,
    pub border_width: f32,
}

impl Default for CandleStyle {
    fn default() -> Self {
        Self {
            kind: CandleKind::Hollow,
            body_ratio: 0.7,
            wick_width: 1.0,
            border_width: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LineStyle {
    pub fild: F,
    pub thick: f32,
}

impl Default for LineStyle {
    fn default() -> Self {
        Self {
            fild: F::C,
            thick: 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DataViewMode {
    #[default]
    Candle,
    Line,
}

#[derive(Clone, Copy, Debug)]
pub struct DataView {
    pub orig_mode: DataViewMode,
    pub mode: DataViewMode,
    pub candle: CandleStyle,
    pub palette: Option<()>,
    pub line: LineStyle,
    pub on_overflow: Option<DataViewMode>,
    overflowed: bool,
}


// #[derive(Clone, Copy, Debug)]
// pub struct XC {
//     pub style: CandleStyle,
//     pub on_overflow: Option<DataViewMode>,
// }


impl Default for DataView {
    fn default() -> Self {
        Self {
            orig_mode: DataViewMode::default(),
            mode: DataViewMode::default(),
            candle: CandleStyle::default(),
            palette: None,
            line: LineStyle::default(),
            on_overflow: Some(DataViewMode::Line),
            overflowed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Style {
    pub data_view: DataView,
}

#[derive(Clone, Debug)]
pub struct State {
    data: OHLCVT,
    visible: usize,
    max_visible: usize,
    offset: usize,
    pub style: Style,
}

impl State {
    pub fn new(data: OHLCVT) -> Self {
        Self {
            data,
            visible: VISIBLE_CANDLES,
            max_visible: VISIBLE_CANDLES,
            offset: 0,
            style: Style::default(),
        }
    }

    pub fn end(&self) -> usize {
        self.data.len() - self.offset
    }

    pub fn start(&self) -> usize {
        self.end().saturating_sub(self.visible)
    }

    pub fn len(&self) -> usize {
        self.end() - self.start()
    }

    pub fn visible(&self) -> impl Iterator<Item = Bar> + '_ {
        (self.start()..self.end()).filter_map(|i| self.data.bar(i))
    }

    pub fn last(&self) -> Option<Bar> {
        self.data.last()
    }

    pub fn time(&self, i: usize) -> f64 {
        self.data.field(F::T)[self.start() + i]
    }

    pub fn price_range(&self) -> (f64, f64) {
        let (lo, hi) = self.data.min_max(self.start()..self.end());
        let pad = ((hi - lo) * PRICE_PADDING).max(f64::EPSILON);
        (lo - pad, hi + pad)
    }

    pub fn price_ticks(&self) -> Vec<f64> {
        let (lo, hi) = self.price_range();
        let step = nice_step((hi - lo) / PRICE_TICKS);
        let first = (lo / step).ceil() as i64;
        let last = (hi / step).floor() as i64;
        (first..=last).map(|i| i as f64 * step).collect()
    }

    pub fn time_ticks(&self) -> impl Iterator<Item = usize> {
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

    pub fn scroll(&mut self, bars: isize, cx: &mut Context<Self>) {
        let max = self.data.len().saturating_sub(1);
        self.offset = self.offset.saturating_add_signed(bars).min(max);
        cx.notify();
    }

    pub fn zoom(&mut self, factor: f32, cx: &mut Context<Self>) {
        let mut visible = ((self.visible as f32 * factor).round() as usize).max(1);
        if self.max_visible > 0 && self.style.data_view.on_overflow.is_some() {
            visible = visible.min(self.max_visible * 200);
        }
        self.visible = visible;
        self.sync_overflow_mode();
        cx.notify();
    }

    pub fn update_chart_bounds(&mut self, b: Bounds<Pixels>, w: &mut Window) {
        self.max_visible = (f32::from(b.size.width)
            * w.scale_factor()
            * self.style.data_view.candle.body_ratio) as usize;
        self.sync_overflow_mode();
    }

    fn sync_overflow_mode(&mut self) {
        let overflow = self.max_visible > 0 && self.visible > self.max_visible;
        let dv = &mut self.style.data_view;
        if overflow == dv.overflowed {
            return;
        }
        match (overflow, dv.on_overflow) {
            (true, Some(mode)) => {
                dv.orig_mode = dv.mode;
                dv.mode = mode;
                dv.overflowed = true;
            }
            (false, _) => {
                dv.mode = dv.orig_mode;
                dv.overflowed = false;
            }
            _ => {}
        }
    }
}
