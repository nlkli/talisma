use super::prelude::*;
use anyhow::{Context, bail};
use rand::Rng;
use rand_distr::{Distribution, Normal};
use rayon::prelude::*;
use std::collections::VecDeque;
use std::{
    io::{Read, Write},
    ops::{Index, Range},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum F {
    O,
    H,
    L,
    C,
    V,
    T,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Bar {
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    pub v: f64,
    /// Candle open time, Unix milliseconds
    pub t: f64,
}

impl TryFrom<&[f64]> for Bar {
    type Error = anyhow::Error;

    fn try_from(value: &[f64]) -> Result<Self, Self::Error> {
        let [t, o, h, l, c, v] = *value else {
            bail!("expected 6 elements for Bar, got {}", value.len());
        };
        for (name, x) in [("t", t), ("o", o), ("h", h), ("l", l), ("c", c), ("v", v)] {
            if !x.is_finite() {
                bail!("Bar field `{name}` is not finite: {x}");
            }
        }
        if h < l {
            bail!("invalid bar: high ({h}) < low ({l})");
        }
        if h < o.max(c) || l > o.min(c) {
            bail!("invalid bar: open/close outside [low, high] range (o={o}, h={h}, l={l}, c={c})");
        }
        if v < 0.0 {
            bail!("invalid bar: negative volume ({v})");
        }
        Ok(Bar { o, h, l, c, v, t })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OHLC(pub [f64; 4]);

impl Deref for OHLC {
    type Target = [f64; 4];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl OHLC {
    pub const fn field(&self, f: F) -> Option<f64> {
        match f {
            F::O => Some(self.o()),
            F::H => Some(self.h()),
            F::L => Some(self.l()),
            F::C => Some(self.c()),
            F::V | F::T => None,
        }
    }

    pub const fn o(&self) -> f64 {
        self.0[0]
    }

    pub const fn h(&self) -> f64 {
        self.0[1]
    }

    pub const fn l(&self) -> f64 {
        self.0[2]
    }

    pub const fn c(&self) -> f64 {
        self.0[3]
    }

    pub const fn ohlc4(&self) -> f64 {
        (self.o() + self.h() + self.l() + self.c()) * 0.25
    }

    pub const fn hlc3(&self) -> f64 {
        (self.h() + self.l() + self.c()) / 3.0
    }

    pub const fn hl2(&self) -> f64 {
        (self.h() + self.l()) * 0.5
    }

    pub const fn oc2(&self) -> f64 {
        (self.o() + self.c()) * 0.5
    }

    pub const fn hlcc4(&self) -> f64 {
        (self.h() + self.l() + 2.0 * self.c()) * 0.25
    }

    pub const fn range(&self) -> f64 {
        self.h() - self.l()
    }

    pub fn true_range(&self, prev_close: f64) -> f64 {
        self.range()
            .max((self.h() - prev_close).abs())
            .max((self.l() - prev_close).abs())
    }

    pub const fn body(&self) -> f64 {
        (self.c() - self.o()).abs()
    }

    pub const fn is_bullish(&self) -> bool {
        self.c() >= self.o()
    }

    pub fn upper_wick(&self) -> f64 {
        self.h() - self.o().max(self.c())
    }

    pub fn lower_wick(&self) -> f64 {
        self.o().min(self.c()) - self.l()
    }

    /// True range for the first bar, where no previous close exists.
    pub const fn true_range_first(&self) -> f64 {
        self.range()
    }
}

impl Bar {
    pub fn field(&self, f: F) -> f64 {
        match f {
            F::O => self.o,
            F::H => self.h,
            F::L => self.l,
            F::C => self.c,
            F::V => self.v,
            F::T => self.t,
        }
    }

    pub fn ohlc(&self) -> OHLC {
        OHLC([self.o, self.h, self.l, self.c])
    }
}

impl From<Bar> for OHLC {
    fn from(v: Bar) -> Self {
        OHLC([v.o, v.h, v.l, v.c])
    }
}

impl Index<F> for Bar {
    type Output = f64;

    #[inline]
    fn index(&self, f: F) -> &f64 {
        match f {
            F::O => &self.o,
            F::H => &self.h,
            F::L => &self.l,
            F::C => &self.c,
            F::V => &self.v,
            F::T => &self.t,
        }
    }
}

macro_rules! for_each {
    ($self:expr, $method:ident $(, $arg:expr)* $(,)?) => {{
        $self.o.$method($($arg),*);
        $self.h.$method($($arg),*);
        $self.l.$method($($arg),*);
        $self.c.$method($($arg),*);
        $self.v.$method($($arg),*);
        $self.t.$method($($arg),*);
    }};
}

/// Column-oriented storage: all vectors always have the same length
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OHLCVT {
    o: Vec<f64>,
    h: Vec<f64>,
    l: Vec<f64>,
    c: Vec<f64>,
    v: Vec<f64>,
    t: Vec<f64>,
}

impl OHLCVT {
    pub const RAND_DEFAULT_START_PRICE: f64 = 9999.;
    /// 2023-11-14 22:13:20 UTC, Unix milliseconds.
    pub const RAND_DEFAULT_T0: f64 = 1_700_000_000_000.;
    /// One minute, milliseconds.
    pub const RAND_DEFAULT_STEP: f64 = 60_000.;

    pub fn zeros(n: usize) -> Self {
        Self {
            o: vec![0.; n],
            h: vec![0.; n],
            l: vec![0.; n],
            c: vec![0.; n],
            v: vec![0.; n],
            t: vec![0.; n],
        }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            o: Vec::with_capacity(cap),
            h: Vec::with_capacity(cap),
            l: Vec::with_capacity(cap),
            c: Vec::with_capacity(cap),
            v: Vec::with_capacity(cap),
            t: Vec::with_capacity(cap),
        }
    }

    pub fn push(&mut self, bar: Bar) {
        self.o.push(bar.o);
        self.h.push(bar.h);
        self.l.push(bar.l);
        self.c.push(bar.c);
        self.v.push(bar.v);
        self.t.push(bar.t);
    }

    fn clear(&mut self) {
        for_each!(self, clear);
    }

    fn reserve(&mut self, n: usize) {
        for_each!(self, reserve, n);
    }

    fn truncate(&mut self, len: usize) {
        for_each!(self, truncate, len);
    }

    fn extend_from_other(&mut self, other: &Self) {
        self.o.extend_from_slice(&other.o);
        self.h.extend_from_slice(&other.h);
        self.l.extend_from_slice(&other.l);
        self.c.extend_from_slice(&other.c);
        self.v.extend_from_slice(&other.v);
        self.t.extend_from_slice(&other.t);
    }

    pub fn field(&self, f: F) -> &[f64] {
        match f {
            F::O => &self.o,
            F::H => &self.h,
            F::L => &self.l,
            F::C => &self.c,
            F::V => &self.v,
            F::T => &self.t,
        }
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    fn pop(&mut self) -> Option<Bar> {
        Some(Bar {
            o: self.o.pop()?,
            h: self.h.pop()?,
            l: self.l.pop()?,
            c: self.c.pop()?,
            v: self.v.pop()?,
            t: self.t.pop()?,
        })
    }

    pub fn bar(&self, i: usize) -> Option<Bar> {
        Some(Bar {
            o: *self.o.get(i)?,
            h: *self.h.get(i)?,
            l: *self.l.get(i)?,
            c: *self.c.get(i)?,
            v: *self.v.get(i)?,
            t: *self.t.get(i)?,
        })
    }

    pub fn bars(&self) -> impl Iterator<Item = Bar> + '_ {
        (0..self.len()).filter_map(|i| self.bar(i))
    }

    pub fn ohlc(&self, i: usize) -> Option<OHLC> {
        Some(OHLC([
            *self.o.get(i)?,
            *self.h.get(i)?,
            *self.l.get(i)?,
            *self.c.get(i)?,
        ]))
    }

    pub fn ohlc_iter(&self, i: usize) -> impl Iterator<Item = OHLC> + '_ {
        (0..self.len()).filter_map(|i| self.ohlc(i))
    }

    pub fn last(&self) -> Option<Bar> {
        Some(Bar {
            o: *self.o.last()?,
            h: *self.h.last()?,
            l: *self.l.last()?,
            c: *self.c.last()?,
            v: *self.v.last()?,
            t: *self.t.last()?,
        })
    }

    pub fn set_last(&mut self, bar: Bar) {
        let Some(i) = self.len().checked_sub(1) else {
            return;
        };
        self.o[i] = bar.o;
        self.h[i] = bar.h;
        self.l[i] = bar.l;
        self.c[i] = bar.c;
        self.v[i] = bar.v;
        self.t[i] = bar.t;
    }

    pub fn write_random(mut self, start_price: f64, t0: f64, step: f64) -> Self {
        const SIGMA: f64 = 0.002;
        let mut rng = rand::rng();
        let ret = Normal::new(0.0, SIGMA).unwrap();
        let wick = Normal::new(0.0, SIGMA / 2.0).unwrap();
        let mut open = start_price;
        for i in 0..self.len() {
            let r = ret.sample(&mut rng);
            let close = open * r.exp();
            self.o[i] = open;
            self.h[i] = open.max(close) * (1.0 + wick.sample(&mut rng).abs());
            self.l[i] = open.min(close) / (1.0 + wick.sample(&mut rng).abs());
            self.c[i] = close;
            self.v[i] = 100.0 * (1.0 + r.abs() / SIGMA) * rng.random_range(0.5..1.5);
            self.t[i] = t0 + i as f64 * step;
            open = close;
        }
        self
    }

    pub fn write_random_default(self) -> Self {
        self.write_random(
            Self::RAND_DEFAULT_START_PRICE,
            Self::RAND_DEFAULT_T0,
            Self::RAND_DEFAULT_STEP,
        )
    }

    pub fn write_csv<W: Write>(&self, w: W) -> csv::Result<()> {
        let mut wtr = csv::Writer::from_writer(w);
        for b in self.bars() {
            wtr.serialize(b)?;
        }
        wtr.flush()?;
        Ok(())
    }

    pub fn read_csv<R: Read>(r: R) -> csv::Result<Self> {
        let mut out = Self::default();
        for b in csv::Reader::from_reader(r).deserialize() {
            out.push(b?);
        }
        Ok(out)
    }

    pub fn fr(&self) -> Range<usize> {
        0..self.len()
    }

    /// `(min low, max high)` over the bars in `range`; `(NAN, NAN)` if the range is empty.
    pub fn min_max(&self, rng: Range<usize>) -> (f64, f64) {
        let l = &self.l[rng.clone()];
        let h = &self.h[rng];
        if l.is_empty() {
            return (f64::NAN, f64::NAN);
        }
        l.iter()
            .zip(h)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (&l, &h)| {
                (lo.min(l), hi.max(h))
            })
    }

    pub fn mean(&self, rng: Range<usize>, field: F) -> f64 {
        let s = &self[field][rng];
        if s.is_empty() {
            return f64::NAN;
        }
        sum4(s) / s.len() as f64
    }

    pub fn typical_price_into(&self, rng: Range<usize>, out: &mut Vec<f64>) {
        let (h, l, c) = (&self.h[rng.clone()], &self.l[rng.clone()], &self.c[rng]);
        out.clear();
        out.extend((0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.0));
    }

    pub fn returns_into(&self, rng: Range<usize>, out: &mut Vec<f64>) {
        let c = &self.c[rng];
        reset(out, c.len());
        for i in 1..c.len() {
            out[i] = c[i] / c[i - 1] - 1.0;
        }
    }

    pub fn log_returns_into(&self, rng: Range<usize>, out: &mut Vec<f64>) {
        let c = &self.c[rng];
        reset(out, c.len());
        for i in 1..c.len() {
            out[i] = (c[i] / c[i - 1]).ln();
        }
    }

    /// O(n) rolling mean via running sum.
    pub fn sma_into(&self, rng: Range<usize>, field: F, period: usize, out: &mut Vec<f64>) {
        let s = &self[field][rng];
        reset(out, s.len());
        if period == 0 || s.len() < period {
            return;
        }
        let p = period as f64;
        let mut sum: f64 = s[..period].iter().sum();
        out[period - 1] = sum / p;
        for i in period..s.len() {
            sum += s[i] - s[i - period];
            out[i] = sum / p;
        }
    }

    pub fn ema_into(&self, rng: Range<usize>, field: F, period: usize, out: &mut Vec<f64>) {
        let s = &self[field][rng];
        reset(out, s.len());
        ema_into(s, period, out);
    }

    /// `hist` is used as scratch for the slow EMA, then overwritten with the histogram.
    pub fn macd_into(
        &self,
        rng: Range<usize>,
        fast: usize,
        slow: usize,
        signal: usize,
        macd: &mut Vec<f64>,
        sig: &mut Vec<f64>,
        hist: &mut Vec<f64>,
    ) {
        let c = &self.c[rng];
        let n = c.len();
        reset(macd, n);
        reset(sig, n);
        reset(hist, n);

        ema_into(c, fast, macd);
        ema_into(c, slow, hist); // scratch
        for i in 0..n {
            macd[i] -= hist[i]; // NaN propagates during warm-up
        }
        if let Some(first) = macd.iter().position(|x| !x.is_nan()) {
            ema_into(&macd[first..], signal, &mut sig[first..]);
        }
        for i in 0..n {
            hist[i] = macd[i] - sig[i];
        }
    }

    /// First bar in the range has no previous close, so TR = h - l there.
    pub fn true_range_into(&self, rng: Range<usize>, out: &mut Vec<f64>) {
        let (h, l, c) = (&self.h[rng.clone()], &self.l[rng.clone()], &self.c[rng]);
        out.clear();
        for i in 0..c.len() {
            let hl = h[i] - l[i];
            out.push(if i == 0 {
                hl
            } else {
                hl.max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs())
            });
        }
    }

    /// Wilder's ATR, smoothed in place over the TR buffer.
    pub fn atr_into(&self, rng: Range<usize>, period: usize, out: &mut Vec<f64>) {
        self.true_range_into(rng, out);
        let n = out.len();
        if period == 0 || n < period {
            out.fill(f64::NAN);
            return;
        }
        let p = period as f64;
        let mut a = out[..period].iter().sum::<f64>() / p;
        out[..period - 1].fill(f64::NAN);
        out[period - 1] = a;
        for i in period..n {
            a = (a * (p - 1.0) + out[i]) / p;
            out[i] = a;
        }
    }

    /// Wilder's RSI on close.
    pub fn rsi_into(&self, rng: Range<usize>, period: usize, out: &mut Vec<f64>) {
        let c = &self.c[rng];
        let n = c.len();
        reset(out, n);
        if period == 0 || n <= period {
            return;
        }
        let p = period as f64;
        let (mut g, mut l) = (0.0, 0.0);
        for i in 1..=period {
            let d = c[i] - c[i - 1];
            if d > 0.0 { g += d } else { l -= d }
        }
        g /= p;
        l /= p;
        out[period] = rsi_val(g, l);
        for i in period + 1..n {
            let d = c[i] - c[i - 1];
            let (up, dn) = if d > 0.0 { (d, 0.0) } else { (0.0, -d) };
            g = (g * (p - 1.0) + up) / p;
            l = (l * (p - 1.0) + dn) / p;
            out[i] = rsi_val(g, l);
        }
    }

    pub fn bollinger_into(
        &self,
        rng: Range<usize>,
        period: usize,
        k: f64,
        mid: &mut Vec<f64>,
        up: &mut Vec<f64>,
        lo: &mut Vec<f64>,
    ) {
        let c = &self.c[rng];
        let n = c.len();
        reset(mid, n);
        reset(up, n);
        reset(lo, n);
        if period == 0 || n < period {
            return;
        }
        let p = period as f64;
        for i in period - 1..n {
            let w = &c[i + 1 - period..=i];
            let m = sum4(w) / p;
            let var = w.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / p;
            let sd = var.sqrt();
            mid[i] = m;
            up[i] = m + k * sd;
            lo[i] = m - k * sd;
        }
    }

    /// Donchian channel: (highest high, lowest low), O(n) via monotonic deque.
    pub fn donchian_into(
        &self,
        rng: Range<usize>,
        period: usize,
        hh: &mut Vec<f64>,
        ll: &mut Vec<f64>,
    ) {
        rolling_extreme_into(&self.h[rng.clone()], period, hh, |a, b| a > b);
        rolling_extreme_into(&self.l[rng], period, ll, |a, b| a < b);
    }

    /// Stochastic %K. `scratch` holds the highest-high series.
    pub fn stoch_k_into(
        &self,
        rng: Range<usize>,
        period: usize,
        out: &mut Vec<f64>,
        scratch: &mut Vec<f64>,
    ) {
        self.donchian_into(rng.clone(), period, scratch, out); // out = ll
        let c = &self.c[rng];
        for i in 0..c.len() {
            let r = scratch[i] - out[i];
            out[i] = if r.is_nan() || r == 0.0 {
                f64::NAN
            } else {
                (c[i] - out[i]) / r * 100.0
            };
        }
    }

    pub fn obv_into(&self, rng: Range<usize>, out: &mut Vec<f64>) {
        let (c, v) = (&self.c[rng.clone()], &self.v[rng]);
        out.clear();
        let mut acc = 0.0;
        for i in 0..c.len() {
            if i > 0 {
                if c[i] > c[i - 1] {
                    acc += v[i]
                } else if c[i] < c[i - 1] {
                    acc -= v[i]
                }
            }
            out.push(acc);
        }
    }
}

impl FromIterator<Bar> for OHLCVT {
    fn from_iter<I: IntoIterator<Item = Bar>>(iter: I) -> Self {
        let iter = iter.into_iter();
        let mut out = Self::with_capacity(iter.size_hint().0);
        for b in iter {
            out.push(b);
        }
        out
    }
}

impl Index<F> for OHLCVT {
    type Output = [f64];

    fn index(&self, f: F) -> &[f64] {
        self.field(f)
    }
}

#[inline]
fn reset(out: &mut Vec<f64>, n: usize) {
    out.clear();
    out.resize(n, f64::NAN);
}

#[inline]
fn sum4(s: &[f64]) -> f64 {
    let mut ch = s.chunks_exact(4);
    let mut a = [0.0f64; 4];
    for c in &mut ch {
        a[0] += c[0];
        a[1] += c[1];
        a[2] += c[2];
        a[3] += c[3];
    }
    (a[0] + a[1]) + (a[2] + a[3]) + ch.remainder().iter().sum::<f64>()
}

/// `out.len() == s.len()`, warm-up filled with NaN.
fn ema_into(s: &[f64], period: usize, out: &mut [f64]) {
    out.fill(f64::NAN);
    if period == 0 || s.len() < period {
        return;
    }
    let k = 2.0 / (period as f64 + 1.0);
    let mut e = s[..period].iter().sum::<f64>() / period as f64; // SMA seed
    out[period - 1] = e;
    for i in period..s.len() {
        e += k * (s[i] - e);
        out[i] = e;
    }
}

fn rolling_extreme_into(
    s: &[f64],
    period: usize,
    out: &mut Vec<f64>,
    better: impl Fn(f64, f64) -> bool,
) {
    reset(out, s.len());
    if period == 0 {
        return;
    }
    let mut dq: VecDeque<usize> = VecDeque::with_capacity(period + 1);
    for i in 0..s.len() {
        while dq.back().map_or(false, |&j| !better(s[j], s[i])) {
            dq.pop_back();
        }
        dq.push_back(i);
        if dq[0] + period <= i {
            dq.pop_front();
        }
        if i + 1 >= period {
            out[i] = s[dq[0]];
        }
    }
}

#[inline]
fn rsi_val(gain: f64, loss: f64) -> f64 {
    if loss == 0.0 {
        if gain == 0.0 { 50.0 } else { 100.0 }
    } else {
        100.0 - 100.0 / (1.0 + gain / loss)
    }
}
