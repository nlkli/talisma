use super::prelude::*;
use rand::Rng;
use rand_distr::{Distribution, Normal};
use rayon::prelude::*;
use std::{
    io::{Read, Write},
    ops::Range,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    O,
    H,
    L,
    C,
    V,
    T,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Bar {
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    pub v: f64,
    /// Candle open time, Unix milliseconds.
    pub t: f64,
}

/// Column-oriented storage: all vectors always have the same length.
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
    pub const RAND_DEFAULT_LEN: usize = 2000;
    pub const RAND_DEFAULT_START_PRICE: f64 = 100.0;
    /// 2023-11-14 22:13:20 UTC, Unix milliseconds.
    pub const RAND_DEFAULT_T0: f64 = 1_700_000_000_000.0;
    /// One minute, milliseconds.
    pub const RAND_DEFAULT_STEP: f64 = 60_000.0;

    pub fn push(&mut self, b: Bar) {
        self.o.push(b.o);
        self.h.push(b.h);
        self.l.push(b.l);
        self.c.push(b.c);
        self.v.push(b.v);
        self.t.push(b.t);
    }

    pub fn row(&self, r: Row) -> &[f64] {
        match r {
            Row::O => &self.o,
            Row::H => &self.h,
            Row::L => &self.l,
            Row::C => &self.c,
            Row::V => &self.v,
            Row::T => &self.t,
        }
    }

    pub fn len(&self) -> usize {
        self.t.len()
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

    pub fn bars(&self) -> impl Iterator<Item = Bar> + '_ {
        (0..self.len()).filter_map(|i| self.bar(i))
    }

    /// Random walk: log-returns are normal, wicks scale with volatility,
    /// volume grows with the size of the move.
    pub fn random(n: usize, start_price: f64, t0: f64, step: f64) -> Self {
        const SIGMA: f64 = 0.002;
        let mut rng = rand::rng();
        let ret = Normal::new(0.0, SIGMA).unwrap();
        let wick = Normal::new(0.0, SIGMA / 2.0).unwrap();

        let mut out = Self::default();
        let mut open = start_price;
        for i in 0..n {
            let r = ret.sample(&mut rng);
            let close = open * r.exp();
            out.push(Bar {
                o: open,
                h: open.max(close) * (1.0 + wick.sample(&mut rng).abs()),
                l: open.min(close) / (1.0 + wick.sample(&mut rng).abs()),
                c: close,
                v: 100.0 * (1.0 + r.abs() / SIGMA) * rng.random_range(0.5..1.5),
                t: t0 + i as f64 * step,
            });
            open = close;
        }
        out
    }

    /// Random series with default parameters.
    pub fn random_default() -> Self {
        Self::random(
            Self::RAND_DEFAULT_LEN,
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

    /// `(min low, max high)` over the bars in `range`; `(0.0, 0.0)` if the range is empty.
    ///
    /// # Panics
    /// If `range` is reversed or extends past the end of the data.
    pub fn lh_range(&self, range: Range<usize>) -> (f64, f64) {
        assert!(
            range.start <= range.end && range.end <= self.len(),
            "lh_range: range {range:?} is out of bounds for length {}",
            self.len(),
        );
        let l = &self.l[range.clone()];
        let h = &self.h[range];
        if l.is_empty() {
            return (0.0, 0.0);
        }
        const ID: (f64, f64) = (f64::INFINITY, f64::NEG_INFINITY);
        l.iter()
            .zip(h)
            .fold(ID, |(lo, hi), (&l, &h)| (lo.min(l), hi.max(h)))
    }
}
