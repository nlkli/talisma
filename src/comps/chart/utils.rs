use super::prelude::*;
use crate::models::ohlcvt::Bar;

pub fn bar_color(b: &Bar) -> Rgba {
    rgb(if b.c >= b.o { UP } else { DOWN })
}

pub fn nice_step(raw: f64) -> f64 {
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

pub fn price_y(price: f64, range: (f64, f64), b: Bounds<Pixels>) -> Pixels {
    let t = ((range.1 - price) / (range.1 - range.0)) as f32;
    (b.origin.y + b.size.height * t).round()
}

pub fn slot_center_x(i: usize, n: usize, b: Bounds<Pixels>) -> Pixels {
    b.origin.x + b.size.width / n as f32 * (i as f32 + 0.5)
}

pub fn hline(b: Bounds<Pixels>, y: Pixels) -> Bounds<Pixels> {
    Bounds::new(point(b.origin.x, y), size(b.size.width, px(1.0)))
}

pub fn vline(b: Bounds<Pixels>, x: Pixels) -> Bounds<Pixels> {
    Bounds::new(point(x, b.origin.y), size(px(1.0), b.size.height))
}

pub fn shape(text: String, color: u32, window: &mut Window) -> ShapedLine {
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

pub fn format_time(ms: f64) -> String {
    let s = (ms as i64 / 1000).rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, s % 3600 / 60)
}
