use super::prelude::*;
use anyhow::Context;
use palette::Srgba;

/// Color in `#rrggbb`, `#rrggbbaa` or CSS name (e.g. `rebeccapurple`) format
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct Color(pub Srgba<u8>);

impl Color {
    /// from static str `#rrggbb`, `#rrggbbaa` or CSS name
    #[inline(always)]
    pub fn sc(s: &'static str) -> Self {
        s.parse().expect("invalid color literal")
    }
}

impl Deref for Color {
    type Target = Srgba<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromStr for Color {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let s = s.trim();
        if let Some(c) = palette::named::from_str(s) {
            return Ok(Self(c.into()));
        }
        s.parse::<Srgba<u8>>().map(Self).with_context(|| {
            format!("invalid color `{s}`, expected `#rrggbb`, `#rrggbbaa` or CSS name")
        })
    }
}

impl TryFrom<String> for Color {
    type Error = anyhow::Error;

    fn try_from(s: String) -> anyhow::Result<Self> {
        s.parse()
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (r, g, b, a) = (self.red, self.green, self.blue, self.alpha);
        if a == u8::MAX {
            write!(f, "#{r:02x}{g:02x}{b:02x}")
        } else {
            write!(f, "#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }
}

impl From<Color> for String {
    fn from(c: Color) -> Self {
        c.to_string()
    }
}

impl From<Color> for gpui::Rgba {
    fn from(Color(c): Color) -> Self {
        let c = c.into_format::<f32, f32>();
        Self {
            r: c.red,
            g: c.green,
            b: c.blue,
            a: c.alpha,
        }
    }
}

impl From<Color> for gpui::Hsla {
    fn from(c: Color) -> Self {
        gpui::Rgba::from(c).into()
    }
}

impl From<gpui::Rgba> for Color {
    fn from(c: gpui::Rgba) -> Self {
        Self(Srgba::new(c.r, c.g, c.b, c.a).into_format())
    }
}

impl From<gpui::Hsla> for Color {
    fn from(c: gpui::Hsla) -> Self {
        gpui::Rgba::from(c).into()
    }
}

impl From<Color> for gpui::Fill {
    fn from(c: Color) -> Self {
        gpui::Rgba::from(c).into()
    }
}

impl From<Color> for gpui::Background {
    fn from(c: Color) -> Self {
        gpui::Rgba::from(c).into()
    }
}

impl Color {
    pub const BLANCHEDALMOND: Color = Color(Srgba::<u8> {
        color: palette::named::BLANCHEDALMOND,
        alpha: 255,
    });
    pub const AZURE: Color = Color(Srgba::<u8> {
        color: palette::named::AZURE,
        alpha: 255,
    });
    pub const OLIVE: Color = Color(Srgba::<u8> {
        color: palette::named::OLIVE,
        alpha: 255,
    });
    pub const SLATEBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::SLATEBLUE,
        alpha: 255,
    });
    pub const NAVY: Color = Color(Srgba::<u8> {
        color: palette::named::NAVY,
        alpha: 255,
    });
    pub const BROWN: Color = Color(Srgba::<u8> {
        color: palette::named::BROWN,
        alpha: 255,
    });
    pub const GREENYELLOW: Color = Color(Srgba::<u8> {
        color: palette::named::GREENYELLOW,
        alpha: 255,
    });
    pub const DARKMAGENTA: Color = Color(Srgba::<u8> {
        color: palette::named::DARKMAGENTA,
        alpha: 255,
    });
    pub const LIMEGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::LIMEGREEN,
        alpha: 255,
    });
    pub const DARKOLIVEGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::DARKOLIVEGREEN,
        alpha: 255,
    });
    pub const NAVAJOWHITE: Color = Color(Srgba::<u8> {
        color: palette::named::NAVAJOWHITE,
        alpha: 255,
    });
    pub const MEDIUMAQUAMARINE: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMAQUAMARINE,
        alpha: 255,
    });
    pub const LIME: Color = Color(Srgba::<u8> {
        color: palette::named::LIME,
        alpha: 255,
    });
    pub const CHOCOLATE: Color = Color(Srgba::<u8> {
        color: palette::named::CHOCOLATE,
        alpha: 255,
    });
    pub const GOLD: Color = Color(Srgba::<u8> {
        color: palette::named::GOLD,
        alpha: 255,
    });
    pub const TOMATO: Color = Color(Srgba::<u8> {
        color: palette::named::TOMATO,
        alpha: 255,
    });
    pub const PEACHPUFF: Color = Color(Srgba::<u8> {
        color: palette::named::PEACHPUFF,
        alpha: 255,
    });
    pub const LIGHTSALMON: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSALMON,
        alpha: 255,
    });
    pub const LIGHTSLATEGREY: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSLATEGREY,
        alpha: 255,
    });
    pub const AQUAMARINE: Color = Color(Srgba::<u8> {
        color: palette::named::AQUAMARINE,
        alpha: 255,
    });
    pub const TEAL: Color = Color(Srgba::<u8> {
        color: palette::named::TEAL,
        alpha: 255,
    });
    pub const LIGHTPINK: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTPINK,
        alpha: 255,
    });
    pub const MEDIUMVIOLETRED: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMVIOLETRED,
        alpha: 255,
    });
    pub const TAN: Color = Color(Srgba::<u8> {
        color: palette::named::TAN,
        alpha: 255,
    });
    pub const LEMONCHIFFON: Color = Color(Srgba::<u8> {
        color: palette::named::LEMONCHIFFON,
        alpha: 255,
    });
    pub const GREEN: Color = Color(Srgba::<u8> {
        color: palette::named::GREEN,
        alpha: 255,
    });
    pub const OLIVEDRAB: Color = Color(Srgba::<u8> {
        color: palette::named::OLIVEDRAB,
        alpha: 255,
    });
    pub const DEEPSKYBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::DEEPSKYBLUE,
        alpha: 255,
    });
    pub const DARKGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::DARKGRAY,
        alpha: 255,
    });
    pub const LIGHTGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTGREEN,
        alpha: 255,
    });
    pub const MINTCREAM: Color = Color(Srgba::<u8> {
        color: palette::named::MINTCREAM,
        alpha: 255,
    });
    pub const SALMON: Color = Color(Srgba::<u8> {
        color: palette::named::SALMON,
        alpha: 255,
    });
    pub const DODGERBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::DODGERBLUE,
        alpha: 255,
    });
    pub const MEDIUMTURQUOISE: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMTURQUOISE,
        alpha: 255,
    });
    pub const STEELBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::STEELBLUE,
        alpha: 255,
    });
    pub const LIGHTGREY: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTGREY,
        alpha: 255,
    });
    pub const MEDIUMORCHID: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMORCHID,
        alpha: 255,
    });
    pub const SKYBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::SKYBLUE,
        alpha: 255,
    });
    pub const DARKVIOLET: Color = Color(Srgba::<u8> {
        color: palette::named::DARKVIOLET,
        alpha: 255,
    });
    pub const MEDIUMSEAGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMSEAGREEN,
        alpha: 255,
    });
    pub const PALETURQUOISE: Color = Color(Srgba::<u8> {
        color: palette::named::PALETURQUOISE,
        alpha: 255,
    });
    pub const PLUM: Color = Color(Srgba::<u8> {
        color: palette::named::PLUM,
        alpha: 255,
    });
    pub const BLUEVIOLET: Color = Color(Srgba::<u8> {
        color: palette::named::BLUEVIOLET,
        alpha: 255,
    });
    pub const LIGHTSLATEGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSLATEGRAY,
        alpha: 255,
    });
    pub const SLATEGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::SLATEGRAY,
        alpha: 255,
    });
    pub const IVORY: Color = Color(Srgba::<u8> {
        color: palette::named::IVORY,
        alpha: 255,
    });
    pub const SNOW: Color = Color(Srgba::<u8> {
        color: palette::named::SNOW,
        alpha: 255,
    });
    pub const CORNSILK: Color = Color(Srgba::<u8> {
        color: palette::named::CORNSILK,
        alpha: 255,
    });
    pub const DARKGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::DARKGREEN,
        alpha: 255,
    });
    pub const ORCHID: Color = Color(Srgba::<u8> {
        color: palette::named::ORCHID,
        alpha: 255,
    });
    pub const BISQUE: Color = Color(Srgba::<u8> {
        color: palette::named::BISQUE,
        alpha: 255,
    });
    pub const PURPLE: Color = Color(Srgba::<u8> {
        color: palette::named::PURPLE,
        alpha: 255,
    });
    pub const ORANGE: Color = Color(Srgba::<u8> {
        color: palette::named::ORANGE,
        alpha: 255,
    });
    pub const LINEN: Color = Color(Srgba::<u8> {
        color: palette::named::LINEN,
        alpha: 255,
    });
    pub const DARKSLATEBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::DARKSLATEBLUE,
        alpha: 255,
    });
    pub const GREY: Color = Color(Srgba::<u8> {
        color: palette::named::GREY,
        alpha: 255,
    });
    pub const BEIGE: Color = Color(Srgba::<u8> {
        color: palette::named::BEIGE,
        alpha: 255,
    });
    pub const FORESTGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::FORESTGREEN,
        alpha: 255,
    });
    pub const LAVENDER: Color = Color(Srgba::<u8> {
        color: palette::named::LAVENDER,
        alpha: 255,
    });
    pub const DARKSEAGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::DARKSEAGREEN,
        alpha: 255,
    });
    pub const LAVENDERBLUSH: Color = Color(Srgba::<u8> {
        color: palette::named::LAVENDERBLUSH,
        alpha: 255,
    });
    pub const TURQUOISE: Color = Color(Srgba::<u8> {
        color: palette::named::TURQUOISE,
        alpha: 255,
    });
    pub const DARKKHAKI: Color = Color(Srgba::<u8> {
        color: palette::named::DARKKHAKI,
        alpha: 255,
    });
    pub const GRAY: Color = Color(Srgba::<u8> {
        color: palette::named::GRAY,
        alpha: 255,
    });
    pub const LIGHTSEAGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSEAGREEN,
        alpha: 255,
    });
    pub const PALEGOLDENROD: Color = Color(Srgba::<u8> {
        color: palette::named::PALEGOLDENROD,
        alpha: 255,
    });
    pub const POWDERBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::POWDERBLUE,
        alpha: 255,
    });
    pub const YELLOWGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::YELLOWGREEN,
        alpha: 255,
    });
    pub const LIGHTBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTBLUE,
        alpha: 255,
    });
    pub const YELLOW: Color = Color(Srgba::<u8> {
        color: palette::named::YELLOW,
        alpha: 255,
    });
    pub const INDIGO: Color = Color(Srgba::<u8> {
        color: palette::named::INDIGO,
        alpha: 255,
    });
    pub const PERU: Color = Color(Srgba::<u8> {
        color: palette::named::PERU,
        alpha: 255,
    });
    pub const DARKORCHID: Color = Color(Srgba::<u8> {
        color: palette::named::DARKORCHID,
        alpha: 255,
    });
    pub const DARKRED: Color = Color(Srgba::<u8> {
        color: palette::named::DARKRED,
        alpha: 255,
    });
    pub const SLATEGREY: Color = Color(Srgba::<u8> {
        color: palette::named::SLATEGREY,
        alpha: 255,
    });
    pub const OLDLACE: Color = Color(Srgba::<u8> {
        color: palette::named::OLDLACE,
        alpha: 255,
    });
    pub const CORNFLOWERBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::CORNFLOWERBLUE,
        alpha: 255,
    });
    pub const DARKSLATEGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::DARKSLATEGRAY,
        alpha: 255,
    });
    pub const GOLDENROD: Color = Color(Srgba::<u8> {
        color: palette::named::GOLDENROD,
        alpha: 255,
    });
    pub const DARKSALMON: Color = Color(Srgba::<u8> {
        color: palette::named::DARKSALMON,
        alpha: 255,
    });
    pub const DARKGOLDENROD: Color = Color(Srgba::<u8> {
        color: palette::named::DARKGOLDENROD,
        alpha: 255,
    });
    pub const KHAKI: Color = Color(Srgba::<u8> {
        color: palette::named::KHAKI,
        alpha: 255,
    });
    pub const FUCHSIA: Color = Color(Srgba::<u8> {
        color: palette::named::FUCHSIA,
        alpha: 255,
    });
    pub const MAGENTA: Color = Color(Srgba::<u8> {
        color: palette::named::MAGENTA,
        alpha: 255,
    });
    pub const WHITE: Color = Color(Srgba::<u8> {
        color: palette::named::WHITE,
        alpha: 255,
    });
    pub const VIOLET: Color = Color(Srgba::<u8> {
        color: palette::named::VIOLET,
        alpha: 255,
    });
    pub const BLUE: Color = Color(Srgba::<u8> {
        color: palette::named::BLUE,
        alpha: 255,
    });
    pub const CRIMSON: Color = Color(Srgba::<u8> {
        color: palette::named::CRIMSON,
        alpha: 255,
    });
    pub const LIGHTGOLDENRODYELLOW: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTGOLDENRODYELLOW,
        alpha: 255,
    });
    pub const MAROON: Color = Color(Srgba::<u8> {
        color: palette::named::MAROON,
        alpha: 255,
    });
    pub const MEDIUMPURPLE: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMPURPLE,
        alpha: 255,
    });
    pub const DARKBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::DARKBLUE,
        alpha: 255,
    });
    pub const CORAL: Color = Color(Srgba::<u8> {
        color: palette::named::CORAL,
        alpha: 255,
    });
    pub const DEEPPINK: Color = Color(Srgba::<u8> {
        color: palette::named::DEEPPINK,
        alpha: 255,
    });
    pub const MOCCASIN: Color = Color(Srgba::<u8> {
        color: palette::named::MOCCASIN,
        alpha: 255,
    });
    pub const LIGHTSTEELBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSTEELBLUE,
        alpha: 255,
    });
    pub const LAWNGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::LAWNGREEN,
        alpha: 255,
    });
    pub const MEDIUMSPRINGGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMSPRINGGREEN,
        alpha: 255,
    });
    pub const BLACK: Color = Color(Srgba::<u8> {
        color: palette::named::BLACK,
        alpha: 255,
    });
    pub const ANTIQUEWHITE: Color = Color(Srgba::<u8> {
        color: palette::named::ANTIQUEWHITE,
        alpha: 255,
    });
    pub const LIGHTCORAL: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTCORAL,
        alpha: 255,
    });
    pub const MIDNIGHTBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::MIDNIGHTBLUE,
        alpha: 255,
    });
    pub const LIGHTSKYBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTSKYBLUE,
        alpha: 255,
    });
    pub const BURLYWOOD: Color = Color(Srgba::<u8> {
        color: palette::named::BURLYWOOD,
        alpha: 255,
    });
    pub const RED: Color = Color(Srgba::<u8> {
        color: palette::named::RED,
        alpha: 255,
    });
    pub const LIGHTCYAN: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTCYAN,
        alpha: 255,
    });
    pub const SANDYBROWN: Color = Color(Srgba::<u8> {
        color: palette::named::SANDYBROWN,
        alpha: 255,
    });
    pub const DARKGREY: Color = Color(Srgba::<u8> {
        color: palette::named::DARKGREY,
        alpha: 255,
    });
    pub const SILVER: Color = Color(Srgba::<u8> {
        color: palette::named::SILVER,
        alpha: 255,
    });
    pub const SPRINGGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::SPRINGGREEN,
        alpha: 255,
    });
    pub const LIGHTGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTGRAY,
        alpha: 255,
    });
    pub const GHOSTWHITE: Color = Color(Srgba::<u8> {
        color: palette::named::GHOSTWHITE,
        alpha: 255,
    });
    pub const ROSYBROWN: Color = Color(Srgba::<u8> {
        color: palette::named::ROSYBROWN,
        alpha: 255,
    });
    pub const ALICEBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::ALICEBLUE,
        alpha: 255,
    });
    pub const DIMGRAY: Color = Color(Srgba::<u8> {
        color: palette::named::DIMGRAY,
        alpha: 255,
    });
    pub const AQUA: Color = Color(Srgba::<u8> {
        color: palette::named::AQUA,
        alpha: 255,
    });
    pub const DARKORANGE: Color = Color(Srgba::<u8> {
        color: palette::named::DARKORANGE,
        alpha: 255,
    });
    pub const HOTPINK: Color = Color(Srgba::<u8> {
        color: palette::named::HOTPINK,
        alpha: 255,
    });
    pub const SIENNA: Color = Color(Srgba::<u8> {
        color: palette::named::SIENNA,
        alpha: 255,
    });
    pub const PINK: Color = Color(Srgba::<u8> {
        color: palette::named::PINK,
        alpha: 255,
    });
    pub const DIMGREY: Color = Color(Srgba::<u8> {
        color: palette::named::DIMGREY,
        alpha: 255,
    });
    pub const FIREBRICK: Color = Color(Srgba::<u8> {
        color: palette::named::FIREBRICK,
        alpha: 255,
    });
    pub const SADDLEBROWN: Color = Color(Srgba::<u8> {
        color: palette::named::SADDLEBROWN,
        alpha: 255,
    });
    pub const MISTYROSE: Color = Color(Srgba::<u8> {
        color: palette::named::MISTYROSE,
        alpha: 255,
    });
    pub const CHARTREUSE: Color = Color(Srgba::<u8> {
        color: palette::named::CHARTREUSE,
        alpha: 255,
    });
    pub const ROYALBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::ROYALBLUE,
        alpha: 255,
    });
    pub const CADETBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::CADETBLUE,
        alpha: 255,
    });
    pub const SEAGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::SEAGREEN,
        alpha: 255,
    });
    pub const DARKSLATEGREY: Color = Color(Srgba::<u8> {
        color: palette::named::DARKSLATEGREY,
        alpha: 255,
    });
    pub const LIGHTYELLOW: Color = Color(Srgba::<u8> {
        color: palette::named::LIGHTYELLOW,
        alpha: 255,
    });
    pub const ORANGERED: Color = Color(Srgba::<u8> {
        color: palette::named::ORANGERED,
        alpha: 255,
    });
    pub const GAINSBORO: Color = Color(Srgba::<u8> {
        color: palette::named::GAINSBORO,
        alpha: 255,
    });
    pub const THISTLE: Color = Color(Srgba::<u8> {
        color: palette::named::THISTLE,
        alpha: 255,
    });
    pub const PALEGREEN: Color = Color(Srgba::<u8> {
        color: palette::named::PALEGREEN,
        alpha: 255,
    });
    const DARKTURQUOISE: Color = Color(Srgba::<u8> {
        color: palette::named::DARKTURQUOISE,
        alpha: 255,
    });
    pub const DARKCYAN: Color = Color(Srgba::<u8> {
        color: palette::named::DARKCYAN,
        alpha: 255,
    });
    pub const MEDIUMSLATEBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMSLATEBLUE,
        alpha: 255,
    });
    pub const CYAN: Color = Color(Srgba::<u8> {
        color: palette::named::CYAN,
        alpha: 255,
    });
    pub const FLORALWHITE: Color = Color(Srgba::<u8> {
        color: palette::named::FLORALWHITE,
        alpha: 255,
    });
    pub const REBECCAPURPLE: Color = Color(Srgba::<u8> {
        color: palette::named::REBECCAPURPLE,
        alpha: 255,
    });
    pub const WHEAT: Color = Color(Srgba::<u8> {
        color: palette::named::WHEAT,
        alpha: 255,
    });
    pub const SEASHELL: Color = Color(Srgba::<u8> {
        color: palette::named::SEASHELL,
        alpha: 255,
    });
    pub const HONEYDEW: Color = Color(Srgba::<u8> {
        color: palette::named::HONEYDEW,
        alpha: 255,
    });
    pub const WHITESMOKE: Color = Color(Srgba::<u8> {
        color: palette::named::WHITESMOKE,
        alpha: 255,
    });
    pub const INDIANRED: Color = Color(Srgba::<u8> {
        color: palette::named::INDIANRED,
        alpha: 255,
    });
    pub const PAPAYAWHIP: Color = Color(Srgba::<u8> {
        color: palette::named::PAPAYAWHIP,
        alpha: 255,
    });
    pub const MEDIUMBLUE: Color = Color(Srgba::<u8> {
        color: palette::named::MEDIUMBLUE,
        alpha: 255,
    });
}
