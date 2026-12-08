use super::prelude::*;

/// How connected line segments are joined
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum LineJoin {
    #[default]
    Miter,
    MiterClip,
    Round,
    Bevel,
}

/// How line endpoints are rendered
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum LineCap {
    #[default]
    Butt,
    Square,
    Round,
}

impl From<LineJoin> for lyon_path::LineJoin {
    fn from(join: LineJoin) -> Self {
        match join {
            LineJoin::Miter => Self::Miter,
            LineJoin::MiterClip => Self::MiterClip,
            LineJoin::Round => Self::Round,
            LineJoin::Bevel => Self::Bevel,
        }
    }
}

impl From<LineCap> for lyon_path::LineCap {
    fn from(cap: LineCap) -> Self {
        match cap {
            LineCap::Butt => Self::Butt,
            LineCap::Square => Self::Square,
            LineCap::Round => Self::Round,
        }
    }
}

/// Dash pattern used to render a line
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum LinePattern {
    #[default]
    Solid,
    Dashed,
    Dotted,
    DashDot,
    /// Custom dash and gap lengths
    Custom {
        dash: f32,
        gap: f32,
    },
}

impl LinePattern {
    /// Returns dash and gap lengths relative to the line width.
    pub fn dash_array(self, width: gpui::Pixels) -> Vec<gpui::Pixels> {
        match self {
            Self::Solid => vec![],
            Self::Dashed => vec![width * 4.0, width * 2.0],
            Self::Dotted => vec![width, width * 2.0],
            Self::DashDot => {
                vec![width * 4.0, width * 2.0, width, width * 2.0]
            }
            Self::Custom { dash, gap } => {
                vec![gpui::px(dash), gpui::px(gap)]
            }
        }
    }
}

/// Line appearance and stroke configuration
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Line {
    pub width: f32,
    pub pattern: LinePattern,
    pub join: LineJoin,
    pub cap: LineCap,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            width: 1.0,
            pattern: LinePattern::default(),
            join: LineJoin::default(),
            cap: LineCap::default(),
        }
    }
}

impl Line {
    pub fn path_builder(self) -> gpui::PathBuilder {
        gpui::PathBuilder::from(self)
    }
}

/// Converts line configuration into a GPUI stroke path.
impl From<Line> for gpui::PathBuilder {
    fn from(line: Line) -> Self {
        let width = gpui::px(line.width);
        let mut builder = gpui::PathBuilder::stroke(width);
        let dash = line.pattern.dash_array(width);
        if !dash.is_empty() {
            builder = builder.dash_array(&dash);
        }
        builder.with_style(gpui::PathStyle::Stroke(
            gpui::StrokeOptions::DEFAULT
                .with_line_join(line.join.into())
                .with_line_cap(line.cap.into()),
        ))
    }
}
