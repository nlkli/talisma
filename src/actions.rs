use gpui::Action;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    /// Panes side by side
    Vertical,
    /// Panes stacked top to bottom
    Horizontal,
}

/// tmux-like pane management
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, Action)]
#[action(namespace = mux)]
#[serde(rename_all = "snake_case")]
pub enum Mux {
    /// Move the focused pane's border towards a direction
    Resize {
        direction: Direction,
        /// Percent of the parent pane, default step if omitted
        percent: Option<f32>,
    },
    Split(Axis),
    Close,
    Focus(To),
}

/// Window control
#[derive(Clone, PartialEq, Serialize, Deserialize, JsonSchema, Action)]
#[action(namespace = win)]
#[serde(rename_all = "snake_case")]
pub enum Win {
    Quit,
    Minimize,
    /// Maximize, or restore if already maximized
    Zoom,
    ToggleFullscreen,
    // /// Update window title
    // Title(String),
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum To {
    /// Next pane in order
    Next,
    /// Previous pane in order
    Prev,
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, Action)]
pub struct NoAction;

#[derive(Clone, PartialEq, Serialize, Deserialize, JsonSchema, Action)]
#[action(namespace = chart)]
#[serde(rename_all = "snake_case")]
pub enum Chart {
    Update,
}
