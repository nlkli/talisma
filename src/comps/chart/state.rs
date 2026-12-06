use crate::models::ohlcvt::{Bar, OHLCVT, Row};

use super::prelude::*;
use super::utils::*;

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
        self.end().checked_sub(1).and_then(|i| self.data.bar(i))
    }

    pub fn time(&self, i: usize) -> f64 {
        self.data.row(Row::T)[self.start() + i]
    }

    pub fn price_range(&self) -> (f64, f64) {
        let (lo, hi) = self.data.lh_range(self.start()..self.end());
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
