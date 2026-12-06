use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub ui: Ui,
    pub terminal: Terminal,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ui {
    pub font_size: f32,
    pub border: Option<Color>,
}
impl Default for Ui {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            border: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Terminal {
    pub shell: Option<String>,
    pub scrollback: usize,
}

// #[derive(Debug, Clone, Copy, Deserialize)]
// #[serde(rename_all = "snake_case")]
// pub enum Theme {
//     Dark,
//     Light,
// }

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Color(pub u32);

impl TryFrom<String> for Color {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        s.strip_prefix('#')
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .map(Color)
            .ok_or_else(|| format!("bad color {s:?}, expected #rrggbb"))
    }
}
