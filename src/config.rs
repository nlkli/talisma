use crate::models::color::Color;
use anyhow::Context;
use palette::Srgba;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Config {
    pub theme: Theme,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Theme {
    pub name: String,
    /// Whether this is a light theme.
    pub is_light: bool,
    pub colors: Colors,
}

/// In `bg` and `fg`: `[1]` is main, `[0]` its alternative, `[2..]` further away.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Colors {
    /// Alternating selection backgrounds.
    pub alt_selection: [Color; 2],
    /// Normal ANSI colors.
    pub base: Palette,
    /// `[1]` is main, `[0]` its alternative, `[2..]` progressively further.
    pub bg: [Color; 5],
    /// Bright ANSI colors.
    pub bright: Palette,
    pub comment: Color,
    pub cursor: FgBg,
    pub diff: Diff,
    /// Dim ANSI colors.
    pub dim: Palette,
    /// `[1]` is main, `[0]` its alternative, `[2..]` progressively further.
    pub fg: [Color; 4],
    pub selection: FgBg,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Palette {
    pub black: Color,
    pub blue: Color,
    pub cyan: Color,
    pub green: Color,
    pub magenta: Color,
    pub orange: Color,
    pub pink: Color,
    pub red: Color,
    pub white: Color,
    pub yellow: Color,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FgBg {
    pub fg: Color,
    pub bg: Color,
}

/// Diff highlight backgrounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Diff {
    pub add: Color,
    pub change: Color,
    pub delete: Color,
    /// Changed text within a line.
    pub text: Color,
}
