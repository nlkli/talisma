mod prelude {
    pub use crate::comps::prelude::*;

    pub const BG: u32 = 0x131722;
    pub const GRID: u32 = 0x2a2e39;
    pub const TEXT: u32 = 0xd1d4dc;
    pub const UP: u32 = 0x26a69a;
    pub const DOWN: u32 = 0xef5350;

    pub const VISIBLE_CANDLES: usize = 120;
    pub const BODY_RATIO: f32 = 0.7;
    pub const WICK_WIDTH: f32 = 1.0;
    pub const PRICE_PADDING: f64 = 0.08;
    pub const PRICE_TICKS: f64 = 9.0;
    pub const TIME_LABELS: usize = 8;

    pub const PRICE_BAR_WIDTH: f32 = 72.0;
    pub const TIME_LINE_HEIGHT: f32 = 28.0;
    pub const FONT_SIZE: f32 = 12.0;
    pub const LINE_HEIGHT: f32 = 16.0;
    pub const LABEL_PAD: f32 = 8.0;
    pub const TAG_PAD: f32 = 2.0;
}

pub use crate::comps::Comp;

mod utils;

mod chart;
mod price_bar;
mod state;
mod time_line;
mod data_view;

pub use chart::*;
pub use data_view::*;
pub use price_bar::*;
pub use state::*;
pub use time_line::*;
