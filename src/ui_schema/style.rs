use crate::models::color::Color;
use gpui::{Display, StyleRefinement, Styled};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Common derives and naming for all schema types. Extra derives can be passed as attributes.
macro_rules! schema_enum {
    ($(#[$meta:meta])* $vis:vis enum $name:ident $body:tt) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all = "snake_case")]
        $vis enum $name $body
    };
}

/// `schema_enum!` for fieldless enums: also `Copy`, `Eq`, `Hash`.
macro_rules! plain_enum {
    ($(#[$meta:meta])* $vis:vis enum $name:ident $body:tt) => {
        schema_enum! {
            $(#[$meta])*
            #[derive(Copy, Eq, Hash)]
            $vis enum $name $body
        }
    };
}

schema_enum! {
    /// Absolute length: `{"pixels": 8}` or `{"rems": 0.5}`.
    #[derive(Copy)]
    pub enum AbsoluteLength {
        /// Logical pixels.
        Pixels(f32),
        /// Multiples of the root font size.
        Rems(f32),
    }
}

impl From<f32> for AbsoluteLength {
    fn from(value: f32) -> Self {
        Self::Pixels(value)
    }
}

impl From<AbsoluteLength> for gpui::AbsoluteLength {
    fn from(v: AbsoluteLength) -> Self {
        match v {
            AbsoluteLength::Pixels(v) => Self::Pixels(v.into()),
            AbsoluteLength::Rems(v) => Self::Rems(gpui::Rems(v)),
        }
    }
}

schema_enum! {
    /// Length that cannot be auto: `{"absolute": <AbsoluteLength>}` or `{"fraction": 0.5}`.
    #[derive(Copy)]
    pub enum DefiniteLength {
        Absolute(AbsoluteLength),
        /// Share of the parent size, 0.0–1.0.
        Fraction(f32),
    }
}

impl From<f32> for DefiniteLength {
    fn from(value: f32) -> Self {
        Self::Absolute(value.into())
    }
}

impl From<DefiniteLength> for gpui::DefiniteLength {
    fn from(v: DefiniteLength) -> Self {
        match v {
            DefiniteLength::Absolute(v) => Self::Absolute(v.into()),
            DefiniteLength::Fraction(v) => Self::Fraction(v),
        }
    }
}

schema_enum! {
    /// Size value: `"auto"` or `{"definite": <DefiniteLength>}`.
    #[derive(Copy)]
    pub enum Length {
        Definite(DefiniteLength),
        /// Determined by layout.
        Auto,
    }
}

impl From<f32> for Length {
    fn from(value: f32) -> Self {
        Self::Definite(value.into())
    }
}

impl From<Length> for gpui::Length {
    fn from(v: Length) -> Self {
        match v {
            Length::Definite(v) => Self::Definite(v.into()),
            Length::Auto => Self::Auto,
        }
    }
}

// plain_enum! {
//     /// Mouse cursor shown on hover. Variant docs give the CSS `cursor` equivalent.
//     pub enum CursorStyle {
//         /// `default`
//         Arrow,
//         /// `text`
//         IBeam,
//         /// `crosshair`
//         Crosshair,
//         /// `grabbing`
//         ClosedHand,
//         /// `grab`
//         OpenHand,
//         /// `pointer`
//         PointingHand,
//         /// `w-resize`
//         ResizeLeft,
//         /// `e-resize`
//         ResizeRight,
//         /// `ew-resize`
//         ResizeLeftRight,
//         /// `n-resize`
//         ResizeUp,
//         /// `s-resize`
//         ResizeDown,
//         /// `ns-resize`
//         ResizeUpDown,
//         /// `nesw-resize`
//         ResizeUpLeftDownRight,
//         /// `nwse-resize`
//         ResizeUpRightDownLeft,
//         /// `col-resize`
//         ResizeColumn,
//         /// `row-resize`
//         ResizeRow,
//         /// `vertical-text`
//         IBeamCursorForVerticalLayout,
//         /// `not-allowed`
//         OperationNotAllowed,
//         /// `alias`
//         DragLink,
//         /// `copy`
//         DragCopy,
//         /// `context-menu`
//         ContextualMenu,
//         /// `none` (hidden)
//         None,
//     }
// }
//
// impl From<CursorStyle> for gpui::CursorStyle {
//     fn from(v: CursorStyle) -> Self {
//         match v {
//             CursorStyle::Arrow => Self::Arrow,
//             CursorStyle::IBeam => Self::IBeam,
//             CursorStyle::Crosshair => Self::Crosshair,
//             CursorStyle::ClosedHand => Self::ClosedHand,
//             CursorStyle::OpenHand => Self::OpenHand,
//             CursorStyle::PointingHand => Self::PointingHand,
//             CursorStyle::ResizeLeft => Self::ResizeLeft,
//             CursorStyle::ResizeRight => Self::ResizeRight,
//             CursorStyle::ResizeLeftRight => Self::ResizeLeftRight,
//             CursorStyle::ResizeUp => Self::ResizeUp,
//             CursorStyle::ResizeDown => Self::ResizeDown,
//             CursorStyle::ResizeUpDown => Self::ResizeUpDown,
//             CursorStyle::ResizeUpLeftDownRight => Self::ResizeUpLeftDownRight,
//             CursorStyle::ResizeUpRightDownLeft => Self::ResizeUpRightDownLeft,
//             CursorStyle::ResizeColumn => Self::ResizeColumn,
//             CursorStyle::ResizeRow => Self::ResizeRow,
//             CursorStyle::IBeamCursorForVerticalLayout => Self::IBeamCursorForVerticalLayout,
//             CursorStyle::OperationNotAllowed => Self::OperationNotAllowed,
//             CursorStyle::DragLink => Self::DragLink,
//             CursorStyle::DragCopy => Self::DragCopy,
//             CursorStyle::ContextualMenu => Self::ContextualMenu,
//             CursorStyle::None => Self::None,
//         }
//     }
// }

plain_enum! {
    /// CSS `font-style`.
    pub enum FontStyle {
        Normal,
        Italic,
        /// Slanted variant of the regular face (synthesized if the font has no italic).
        Oblique,
    }
}

impl From<FontStyle> for gpui::FontStyle {
    fn from(v: FontStyle) -> Self {
        match v {
            FontStyle::Normal => Self::Normal,
            FontStyle::Italic => Self::Italic,
            FontStyle::Oblique => Self::Oblique,
        }
    }
}

schema_enum! {
    /// Overflowing text handling: `{"truncate": "…"}` cuts the text and appends the given marker.
    #[derive(Eq, Hash)]
    pub enum TextOverflow {
        Truncate(String),
    }
}

impl From<TextOverflow> for gpui::TextOverflow {
    fn from(v: TextOverflow) -> Self {
        match v {
            TextOverflow::Truncate(v) => Self::Truncate(v.into()),
        }
    }
}

/// Text underline
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct UnderlineStyle {
    /// Line thickness in logical pixels.
    pub thickness: f32,
    /// Line color. Omitted = text color.
    pub color: Option<Color>,
    /// Wavy line instead of straight.
    pub wavy: bool,
}

impl Default for UnderlineStyle {
    fn default() -> Self {
        Self {
            thickness: 1.0,
            color: None,
            wavy: false,
        }
    }
}

impl From<UnderlineStyle> for gpui::UnderlineStyle {
    fn from(v: UnderlineStyle) -> Self {
        Self {
            thickness: gpui::px(v.thickness),
            color: v.color.map(Into::into),
            wavy: v.wavy,
        }
    }
}

/// Text strikethrough
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct StrikethroughStyle {
    /// Line thickness in logical pixels.
    pub thickness: f32,
    /// Line color. Omitted = text color.
    pub color: Option<Color>,
}

impl Default for StrikethroughStyle {
    fn default() -> Self {
        Self {
            thickness: 1.0,
            color: None,
        }
    }
}

impl From<StrikethroughStyle> for gpui::StrikethroughStyle {
    fn from(v: StrikethroughStyle) -> Self {
        Self {
            thickness: gpui::px(v.thickness),
            color: v.color.map(Into::into),
        }
    }
}

plain_enum! {
    /// CSS `text-align`.
    pub enum TextAlign {
        Left,
        Center,
        Right,
    }
}

impl From<TextAlign> for gpui::TextAlign {
    fn from(v: TextAlign) -> Self {
        match v {
            TextAlign::Left => Self::Left,
            TextAlign::Center => Self::Center,
            TextAlign::Right => Self::Right,
        }
    }
}

plain_enum! {
    /// Main axis of a flex container (CSS `flex-direction`).
    pub enum FlexDirection {
        Row,
        Column,
        RowReverse,
        ColumnReverse,
    }
}

impl From<FlexDirection> for gpui::FlexDirection {
    fn from(v: FlexDirection) -> Self {
        match v {
            FlexDirection::Row => Self::Row,
            FlexDirection::Column => Self::Column,
            FlexDirection::RowReverse => Self::RowReverse,
            FlexDirection::ColumnReverse => Self::ColumnReverse,
        }
    }
}

plain_enum! {
    /// Whether flex items wrap onto multiple lines (CSS `flex-wrap`).
    pub enum FlexWrap {
        NoWrap,
        Wrap,
        WrapReverse,
    }
}

impl From<FlexWrap> for gpui::FlexWrap {
    fn from(v: FlexWrap) -> Self {
        match v {
            FlexWrap::NoWrap => Self::NoWrap,
            FlexWrap::Wrap => Self::Wrap,
            FlexWrap::WrapReverse => Self::WrapReverse,
        }
    }
}

plain_enum! {
    /// Content distribution along an axis (CSS `justify-content` / `align-content`).
    /// `start`/`end` ignore flex direction; `flex_start`/`flex_end` swap under reverse directions.
    pub enum Justify {
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        /// Fill the container.
        Stretch,
        /// First and last items flush with the edges, equal gaps between items.
        SpaceBetween,
        /// Equal gaps between items and at the edges.
        SpaceEvenly,
        /// Edge gaps are half the gaps between items.
        SpaceAround,
    }
}

// `gpui::JustifyContent` is an alias of `gpui::AlignContent`, so one impl covers both.
impl From<Justify> for gpui::AlignContent {
    fn from(v: Justify) -> Self {
        match v {
            Justify::Start => Self::Start,
            Justify::End => Self::End,
            Justify::FlexStart => Self::FlexStart,
            Justify::FlexEnd => Self::FlexEnd,
            Justify::Center => Self::Center,
            Justify::Stretch => Self::Stretch,
            Justify::SpaceBetween => Self::SpaceBetween,
            Justify::SpaceEvenly => Self::SpaceEvenly,
            Justify::SpaceAround => Self::SpaceAround,
        }
    }
}

plain_enum! {
    /// Item alignment on the cross axis (CSS `align-items` / `align-self`).
    /// `start`/`end` vs `flex_start`/`flex_end` as in `Justify`.
    pub enum Align {
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        Baseline,
        Stretch,
    }
}

// `gpui::AlignSelf` is an alias of `gpui::AlignItems`, so one impl covers both.
impl From<Align> for gpui::AlignItems {
    fn from(v: Align) -> Self {
        match v {
            Align::Start => Self::Start,
            Align::End => Self::End,
            Align::FlexStart => Self::FlexStart,
            Align::FlexEnd => Self::FlexEnd,
            Align::Center => Self::Center,
            Align::Baseline => Self::Baseline,
            Align::Stretch => Self::Stretch,
        }
    }
}

schema_enum! {
    /// One style property of an element (Tailwind-like). Unit attrs are strings (`"flex"`),
    /// others are single-key objects (`{"gap": {"absolute": {"pixels": 8}}}`).
    /// Value is `Length` unless noted: `p*`, `gap` and `line_height` take `DefiniteLength`;
    /// `rounded*`, `border*` widths and `font_size` take `AbsoluteLength`; `*bg`, `fg` and `border_color` take `Color`.
    /// Keys: `m` = margin, `p` = padding; `l`/`r`/`t`/`b` = left/right/top/bottom side;
    /// `tl`/`tr`/`bl`/`br` = corner (`ml`, `border_t`, `rounded_tl`).
    /// `inset`/`left`/`right`/`top`/`bottom` are position offsets.
    /// `shadow_*` are box-shadow presets (sm < md < lg < xl).
    /// `block`/`flex`/`grid`/`hidden` set CSS `display` (`hidden` = `none`).
    pub enum StyleAttr {
        // Color
        /// Background color.
        Bg(Color),
        /// Text color.
        Fg(Color),

        // Size
        /// Width.
        W(Length),
        /// Height.
        H(Length),
        MinW(Length),
        MinH(Length),
        MaxW(Length),
        MaxH(Length),

        // Spacing
        /// Gap between children, both axes.
        Gap(DefiniteLength),
        /// Margin, all sides.
        M(Length),
        Ml(Length),
        Mr(Length),
        Mt(Length),
        Mb(Length),
        /// Padding, all sides.
        P(DefiniteLength),
        Pl(DefiniteLength),
        Pr(DefiniteLength),
        Pt(DefiniteLength),
        Pb(DefiniteLength),

        // Position
        /// Top, right, bottom and left offsets at once.
        Inset(Length),
        Left(Length),
        Right(Length),
        Top(Length),
        Bottom(Length),

        // Border
        /// Border width, all sides.
        Border(AbsoluteLength),
        BorderL(AbsoluteLength),
        BorderR(AbsoluteLength),
        BorderT(AbsoluteLength),
        BorderB(AbsoluteLength),
        BorderColor(Color),
        /// Dashed border instead of solid.
        BorderDashed,
        /// Corner radius, all corners.
        Rounded(AbsoluteLength),
        RoundedTl(AbsoluteLength),
        RoundedTr(AbsoluteLength),
        RoundedBl(AbsoluteLength),
        RoundedBr(AbsoluteLength),

        // Effects
        ShadowSm,
        ShadowMd,
        ShadowLg,
        ShadowXl,
        /// 0.0 (transparent) to 1.0.
        Opacity(f32),

        // Display and flex
        Block,
        Flex,
        Grid,
        Hidden,
        FlexDirection(FlexDirection),
        FlexWrap(FlexWrap),
        FlexBasis(Length),
        /// Share of free space taken (default 0).
        FlexGrow(f32),
        /// Share of overflow absorbed (default 1).
        FlexShrink(f32),
        /// Content distribution along the main axis.
        JustifyContent(Justify),
        /// Content distribution along the cross axis (multi-line containers).
        AlignContent(Justify),
        /// Item alignment on the cross axis.
        AlignItems(Align),
        /// Overrides the parent's `align_items` for this element.
        AlignSelf(Align),
        /// Number of equal-width columns. Use with `grid`.
        GridCols(u16),
        /// Number of equal-height rows. Use with `grid`.
        GridRows(u16),

        // Text
        /// Font family name.
        FontFamily(String),
        FontSize(AbsoluteLength),
        /// `fraction` is relative to the font size.
        LineHeight(DefiniteLength),
        /// 100–900 (400 normal, 700 bold).
        FontWeight(f32),
        FontStyle(FontStyle),
        /// Text highlight color.
        TextBg(Color),
        Underline(UnderlineStyle),
        Strikethrough(StrikethroughStyle),
        /// CSS `white-space: normal`.
        WhitespaceNormal,
        /// CSS `white-space: nowrap`.
        WhitespaceNowrap,
        TextAlign(TextAlign),
        /// Custom overflow marker.
        TextOverflow(TextOverflow),
        /// Ellipsis `…` for overflowing text; combine with `whitespace_nowrap`.
        TextEllipsis,
        /// Single line, overflow hidden and ended with `…` (Tailwind `truncate`).
        Truncate,
        /// Max visible lines, then truncate (Tailwind `line-clamp`).
        LineClamp(usize),

        // // Cursor
        // /// Cursor on hover.
        // Cursor(CursorStyle),

        // // Debug
        // /// Draw a debug outline around the element.
        // Debug,
        // /// Draw debug outlines for the element's descendants.
        // DebugBelow,
    }
}

impl StyleAttr {
    pub fn apply_to(self, mut s: StyleRefinement) -> StyleRefinement {
        match self {
            // Color
            Self::Bg(v) => s = s.bg(gpui::Hsla::from(v)),
            Self::Fg(v) => s = s.text_color(v),

            // Size
            Self::W(v) => s.size.width = Some(v.into()),
            Self::H(v) => s.size.height = Some(v.into()),
            Self::MinW(v) => s.min_size.width = Some(v.into()),
            Self::MinH(v) => s.min_size.height = Some(v.into()),
            Self::MaxW(v) => s.max_size.width = Some(v.into()),
            Self::MaxH(v) => s.max_size.height = Some(v.into()),

            // Spacing
            Self::Gap(v) => {
                let v = Some(v.into());
                (s.gap.width, s.gap.height) = (v, v);
            }
            Self::M(v) => {
                let v = Some(v.into());
                let m = &mut s.margin;
                (m.top, m.right, m.bottom, m.left) = (v, v, v, v);
            }
            Self::Ml(v) => s.margin.left = Some(v.into()),
            Self::Mr(v) => s.margin.right = Some(v.into()),
            Self::Mt(v) => s.margin.top = Some(v.into()),
            Self::Mb(v) => s.margin.bottom = Some(v.into()),
            Self::P(v) => {
                let v = Some(v.into());
                let p = &mut s.padding;
                (p.top, p.right, p.bottom, p.left) = (v, v, v, v);
            }
            Self::Pl(v) => s.padding.left = Some(v.into()),
            Self::Pr(v) => s.padding.right = Some(v.into()),
            Self::Pt(v) => s.padding.top = Some(v.into()),
            Self::Pb(v) => s.padding.bottom = Some(v.into()),

            // Position
            Self::Inset(v) => {
                let v = Some(v.into());
                let i = &mut s.inset;
                (i.top, i.right, i.bottom, i.left) = (v, v, v, v);
            }
            Self::Left(v) => s.inset.left = Some(v.into()),
            Self::Right(v) => s.inset.right = Some(v.into()),
            Self::Top(v) => s.inset.top = Some(v.into()),
            Self::Bottom(v) => s.inset.bottom = Some(v.into()),

            // Border
            Self::Border(v) => {
                let v = Some(v.into());
                let b = &mut s.border_widths;
                (b.top, b.right, b.bottom, b.left) = (v, v, v, v);
            }
            Self::BorderL(v) => s.border_widths.left = Some(v.into()),
            Self::BorderR(v) => s.border_widths.right = Some(v.into()),
            Self::BorderT(v) => s.border_widths.top = Some(v.into()),
            Self::BorderB(v) => s.border_widths.bottom = Some(v.into()),
            Self::BorderColor(v) => s.border_color = Some(v.into()),
            Self::BorderDashed => s = s.border_dashed(),
            Self::Rounded(v) => {
                let v = Some(v.into());
                let c = &mut s.corner_radii;
                (c.top_left, c.top_right, c.bottom_right, c.bottom_left) = (v, v, v, v);
            }
            Self::RoundedTl(v) => s.corner_radii.top_left = Some(v.into()),
            Self::RoundedTr(v) => s.corner_radii.top_right = Some(v.into()),
            Self::RoundedBl(v) => s.corner_radii.bottom_left = Some(v.into()),
            Self::RoundedBr(v) => s.corner_radii.bottom_right = Some(v.into()),

            // Effects
            Self::ShadowSm => s = s.shadow_sm(),
            Self::ShadowMd => s = s.shadow_md(),
            Self::ShadowLg => s = s.shadow_lg(),
            Self::ShadowXl => s = s.shadow_xl(),
            Self::Opacity(v) => s.opacity = Some(v),

            // Display and flex
            Self::Block => s.display = Some(Display::Block),
            Self::Flex => s.display = Some(Display::Flex),
            Self::Grid => s.display = Some(Display::Grid),
            Self::Hidden => s.display = Some(Display::None),
            Self::FlexDirection(v) => s.flex_direction = Some(v.into()),
            Self::FlexWrap(v) => s.flex_wrap = Some(v.into()),
            Self::FlexBasis(v) => s.flex_basis = Some(v.into()),
            Self::FlexGrow(v) => s.flex_grow = Some(v),
            Self::FlexShrink(v) => s.flex_shrink = Some(v),
            Self::JustifyContent(v) => s.justify_content = Some(v.into()),
            Self::AlignContent(v) => s.align_content = Some(v.into()),
            Self::AlignItems(v) => s.align_items = Some(v.into()),
            Self::AlignSelf(v) => s.align_self = Some(v.into()),
            Self::GridCols(v) => s.grid_cols = Some(v),
            Self::GridRows(v) => s.grid_rows = Some(v),

            // Text
            Self::FontFamily(v) => s = s.font_family(v),
            Self::FontSize(v) => s = s.text_size(gpui::AbsoluteLength::from(v)),
            Self::LineHeight(v) => s = s.line_height(gpui::DefiniteLength::from(v)),
            Self::FontWeight(v) => s = s.font_weight(gpui::FontWeight(v)),
            Self::FontStyle(v) => s.text.get_or_insert_default().font_style = Some(v.into()),
            Self::TextBg(v) => s = s.text_bg(v),
            Self::Underline(v) => s.text.get_or_insert_default().underline = Some(v.into()),
            Self::Strikethrough(v) => s.text.get_or_insert_default().strikethrough = Some(v.into()),
            Self::WhitespaceNormal => s = s.whitespace_normal(),
            Self::WhitespaceNowrap => s = s.whitespace_nowrap(),
            Self::TextAlign(v) => s.text.get_or_insert_default().text_align = Some(v.into()),
            Self::TextOverflow(v) => s.text.get_or_insert_default().text_overflow = Some(v.into()),
            Self::TextEllipsis => s = s.text_ellipsis(),
            Self::Truncate => s = s.truncate(),
            Self::LineClamp(v) => s = s.line_clamp(v),

            // // Cursor
            // Self::Cursor(v) => s.mouse_cursor = Some(v.into()),

            // // Debug
            // Self::Debug => s.debug = Some(true),
            // Self::DebugBelow => s.debug_below = Some(true),
        }
        s
    }

    /// Parses one attribute, e.g. `("w", Some("px(10.2)"))`, `("flex", None)`.
    /// Keys are variant names in `snake_case` or `kebab-case`. See `FromStr` impls for value syntax.
    pub fn try_from_key_value(key: &str, value: Option<&str>) -> anyhow::Result<Option<Self>> {
        let key = key.trim().replace('-', "_");
        let value = value.map(str::trim);

        Ok(Some(match (key.as_str(), value) {
            // Unit attributes
            ("border_dashed", None) => Self::BorderDashed,
            ("shadow_sm", None) => Self::ShadowSm,
            ("shadow_md", None) => Self::ShadowMd,
            ("shadow_lg", None) => Self::ShadowLg,
            ("shadow_xl", None) => Self::ShadowXl,
            ("block", None) => Self::Block,
            ("flex", None) => Self::Flex,
            ("grid", None) => Self::Grid,
            ("hidden", None) => Self::Hidden,
            ("whitespace_normal", None) => Self::WhitespaceNormal,
            ("whitespace_nowrap", None) => Self::WhitespaceNowrap,
            ("text_ellipsis", None) => Self::TextEllipsis,
            ("truncate", None) => Self::Truncate,
            // ("debug", None) => Self::Debug,
            // ("debug_below", None) => Self::DebugBelow,
            ("underline", None) => Self::Underline(UnderlineStyle::default()),
            ("strikethrough", None) => Self::Strikethrough(StrikethroughStyle::default()),

            // Color
            ("bg", Some(v)) => Self::Bg(v.parse()?),
            ("fg", Some(v)) => Self::Fg(v.parse()?),

            // Size
            ("w", Some(v)) => Self::W(v.parse()?),
            ("h", Some(v)) => Self::H(v.parse()?),
            ("min_w", Some(v)) => Self::MinW(v.parse()?),
            ("min_h", Some(v)) => Self::MinH(v.parse()?),
            ("max_w", Some(v)) => Self::MaxW(v.parse()?),
            ("max_h", Some(v)) => Self::MaxH(v.parse()?),

            // Spacing
            ("gap", Some(v)) => Self::Gap(v.parse()?),
            ("m", Some(v)) => Self::M(v.parse()?),
            ("ml", Some(v)) => Self::Ml(v.parse()?),
            ("mr", Some(v)) => Self::Mr(v.parse()?),
            ("mt", Some(v)) => Self::Mt(v.parse()?),
            ("mb", Some(v)) => Self::Mb(v.parse()?),
            ("p", Some(v)) => Self::P(v.parse()?),
            ("pl", Some(v)) => Self::Pl(v.parse()?),
            ("pr", Some(v)) => Self::Pr(v.parse()?),
            ("pt", Some(v)) => Self::Pt(v.parse()?),
            ("pb", Some(v)) => Self::Pb(v.parse()?),

            // Position
            ("inset", Some(v)) => Self::Inset(v.parse()?),
            ("left", Some(v)) => Self::Left(v.parse()?),
            ("right", Some(v)) => Self::Right(v.parse()?),
            ("top", Some(v)) => Self::Top(v.parse()?),
            ("bottom", Some(v)) => Self::Bottom(v.parse()?),

            // Border
            ("border", Some(v)) => Self::Border(v.parse()?),
            ("border_l", Some(v)) => Self::BorderL(v.parse()?),
            ("border_r", Some(v)) => Self::BorderR(v.parse()?),
            ("border_t", Some(v)) => Self::BorderT(v.parse()?),
            ("border_b", Some(v)) => Self::BorderB(v.parse()?),
            ("border_color", Some(v)) => Self::BorderColor(v.parse()?),
            ("rounded", Some(v)) => Self::Rounded(v.parse()?),
            ("rounded_tl", Some(v)) => Self::RoundedTl(v.parse()?),
            ("rounded_tr", Some(v)) => Self::RoundedTr(v.parse()?),
            ("rounded_bl", Some(v)) => Self::RoundedBl(v.parse()?),
            ("rounded_br", Some(v)) => Self::RoundedBr(v.parse()?),

            // Effects
            ("opacity", Some(v)) => Self::Opacity(v.parse()?),

            // Display and flex
            ("flex_direction", Some(v)) => Self::FlexDirection(parse_enum(v)?),
            ("flex_wrap", Some(v)) => Self::FlexWrap(parse_enum(v)?),
            ("flex_basis", Some(v)) => Self::FlexBasis(v.parse()?),
            ("flex_grow", Some(v)) => Self::FlexGrow(v.parse()?),
            ("flex_shrink", Some(v)) => Self::FlexShrink(v.parse()?),
            ("justify_content", Some(v)) => Self::JustifyContent(parse_enum(v)?),
            ("align_content", Some(v)) => Self::AlignContent(parse_enum(v)?),
            ("align_items", Some(v)) => Self::AlignItems(parse_enum(v)?),
            ("align_self", Some(v)) => Self::AlignSelf(parse_enum(v)?),
            ("grid_cols", Some(v)) => Self::GridCols(v.parse()?),
            ("grid_rows", Some(v)) => Self::GridRows(v.parse()?),

            // Text
            ("font_family", Some(v)) => Self::FontFamily(v.into()),
            ("font_size", Some(v)) => Self::FontSize(v.parse()?),
            ("line_height", Some(v)) => Self::LineHeight(v.parse()?),
            ("font_weight", Some(v)) => Self::FontWeight(v.parse()?),
            ("font_style", Some(v)) => Self::FontStyle(parse_enum(v)?),
            ("text_bg", Some(v)) => Self::TextBg(v.parse()?),
            ("underline", Some(v)) => Self::Underline(v.parse()?),
            ("strikethrough", Some(v)) => Self::Strikethrough(v.parse()?),
            ("text_align", Some(v)) => Self::TextAlign(parse_enum(v)?),
            ("text_overflow", Some(v)) => Self::TextOverflow(TextOverflow::Truncate(v.into())),
            ("line_clamp", Some(v)) => Self::LineClamp(v.parse()?),

            // ("cursor", Some(v)) => Self::Cursor(parse_enum(v)?),
            _ => return Ok(None),
        }))
    }
}

/// Splits `name(number)`.
fn call(s: &str) -> Option<(&str, f32)> {
    let (name, rest) = s.trim().split_once('(')?;
    Some((name.trim(), rest.strip_suffix(')')?.trim().parse().ok()?))
}

/// Parses unit-only enums by their serde (`snake_case`) names.
fn parse_enum<T: serde::de::DeserializeOwned>(s: &str) -> anyhow::Result<T> {
    let de: serde::de::value::StrDeserializer<serde::de::value::Error> =
        serde::de::IntoDeserializer::into_deserializer(s);
    Ok(T::deserialize(de)?)
}

/// `px(N)`, `rem(N)` or bare `N` (pixels).
impl FromStr for AbsoluteLength {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        Ok(match call(s) {
            Some(("px", v)) => Self::Pixels(v),
            Some(("rem" | "rems", v)) => Self::Rems(v),
            Some((name, _)) => anyhow::bail!("unknown unit `{name}`, expected px or rem"),
            None => Self::Pixels(s.trim().parse()?),
        })
    }
}

/// `frac(N)`, `N%` or an `AbsoluteLength`.
impl FromStr for DefiniteLength {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        if let Some(("frac" | "fraction", v)) = call(s) {
            Ok(Self::Fraction(v))
        } else if let Some(p) = s.trim().strip_suffix('%') {
            Ok(Self::Fraction(p.trim().parse::<f32>()? / 100.0))
        } else {
            Ok(Self::Absolute(s.parse()?))
        }
    }
}

/// `auto` or a `DefiniteLength`.
impl FromStr for Length {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        match s.trim() {
            "auto" => Ok(Self::Auto),
            _ => Ok(Self::Definite(s.parse()?)),
        }
    }
}

/// Space-separated tokens in any order: `px(N)` thickness, a color, `wavy`.
impl FromStr for UnderlineStyle {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let mut u = Self::default();
        for t in s.split_whitespace() {
            match (t, call(t)) {
                ("wavy", _) => u.wavy = true,
                (_, Some(("px", v))) => u.thickness = v,
                _ => u.color = Some(t.parse()?),
            }
        }
        Ok(u)
    }
}

/// Same tokens as `UnderlineStyle`, except `wavy`.
impl FromStr for StrikethroughStyle {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let u: UnderlineStyle = s.parse()?;
        if u.wavy {
            anyhow::bail!("strikethrough cannot be wavy");
        }
        Ok(Self {
            thickness: u.thickness,
            color: u.color,
        })
    }
}

/// Generates `From<gpui enum> for schema enum` for enums with identical variant names.
macro_rules! from_gpui {
    ($g:ty => $t:ident { $($v:ident),* $(,)? }) => {
        impl From<$g> for $t {
            fn from(v: $g) -> Self {
                match v { $(<$g>::$v => Self::$v,)* }
            }
        }
    };
}

// from_gpui!(gpui::CursorStyle => CursorStyle {
//     Arrow, IBeam, Crosshair, ClosedHand, OpenHand, PointingHand, ResizeLeft, ResizeRight,
//     ResizeLeftRight, ResizeUp, ResizeDown, ResizeUpDown, ResizeUpLeftDownRight,
//     ResizeUpRightDownLeft, ResizeColumn, ResizeRow, IBeamCursorForVerticalLayout,
//     OperationNotAllowed, DragLink, DragCopy, ContextualMenu, None,
// });
from_gpui!(gpui::TextAlign => TextAlign { Left, Center, Right });
from_gpui!(gpui::FontStyle => FontStyle { Normal, Italic, Oblique });
from_gpui!(gpui::FlexDirection => FlexDirection { Row, Column, RowReverse, ColumnReverse });
from_gpui!(gpui::FlexWrap => FlexWrap { NoWrap, Wrap, WrapReverse });
from_gpui!(gpui::AlignContent => Justify {
    Start, End, FlexStart, FlexEnd, Center, Stretch, SpaceBetween, SpaceEvenly, SpaceAround,
});
from_gpui!(gpui::AlignItems => Align {
    Start, End, FlexStart, FlexEnd, Center, Baseline, Stretch,
});

impl From<gpui::AbsoluteLength> for AbsoluteLength {
    fn from(v: gpui::AbsoluteLength) -> Self {
        match v {
            gpui::AbsoluteLength::Pixels(v) => Self::Pixels(v.into()),
            gpui::AbsoluteLength::Rems(v) => Self::Rems(v.0),
        }
    }
}

impl From<gpui::DefiniteLength> for DefiniteLength {
    fn from(v: gpui::DefiniteLength) -> Self {
        match v {
            gpui::DefiniteLength::Absolute(v) => Self::Absolute(v.into()),
            gpui::DefiniteLength::Fraction(v) => Self::Fraction(v),
        }
    }
}

impl From<gpui::Length> for Length {
    fn from(v: gpui::Length) -> Self {
        match v {
            gpui::Length::Definite(v) => Self::Definite(v.into()),
            gpui::Length::Auto => Self::Auto,
        }
    }
}

impl From<gpui::UnderlineStyle> for UnderlineStyle {
    fn from(v: gpui::UnderlineStyle) -> Self {
        Self {
            thickness: v.thickness.into(),
            color: v.color.map(Into::into),
            wavy: v.wavy,
        }
    }
}

impl From<gpui::StrikethroughStyle> for StrikethroughStyle {
    fn from(v: gpui::StrikethroughStyle) -> Self {
        Self {
            thickness: v.thickness.into(),
            color: v.color.map(Into::into),
        }
    }
}

/// Pushes `all` if the four sides are set and equal, otherwise each set side separately.
/// Order of `sides` and `each` must match.
fn push_sides<G, T>(
    res: &mut Vec<StyleAttr>,
    sides: [Option<G>; 4],
    all: fn(T) -> StyleAttr,
    each: [fn(T) -> StyleAttr; 4],
) where
    T: From<G> + Copy + PartialEq,
{
    let v = sides.map(|v| v.map(T::from));
    if let [Some(a), Some(b), Some(c), Some(d)] = v {
        if a == b && b == c && c == d {
            res.push(all(a));
            return;
        }
    }
    for (v, f) in v.into_iter().zip(each) {
        res.extend(v.map(f));
    }
}

// NOTE: It sucks.
/// Reads the color of a solid background. Gradients and patterns return `None`.
/// `Background` fields are private, so this goes through its serde representation.
fn solid_color(bg: &gpui::Background) -> Option<gpui::Hsla> {
    if !format!("{bg:?}").starts_with("Solid(") {
        return None;
    }
    let v = serde_json::to_value(bg).ok()?;
    serde_json::from_value(v.get("solid")?.clone()).ok()
}

/// Converts a style refinement into attributes (inverse of `apply`).
/// Properties without a `StyleAttr` equivalent (overflow, visibility, box shadows,
/// grid location, aspect ratio, ...) are skipped.
pub fn style_to_attrs(s: &StyleRefinement, res: &mut Vec<StyleAttr>) {
    macro_rules! push {
        ($field:expr, $variant:expr) => {
            if let Some(v) = $field {
                res.push($variant(v.into()));
            }
        };
    }

    // Color
    if let Some(gpui::Fill::Color(bg)) = &s.background {
        if let Some(c) = solid_color(bg) {
            res.push(StyleAttr::Bg(c.into()));
        }
    }

    // Size
    push!(s.size.width, StyleAttr::W);
    push!(s.size.height, StyleAttr::H);
    push!(s.min_size.width, StyleAttr::MinW);
    push!(s.min_size.height, StyleAttr::MinH);
    push!(s.max_size.width, StyleAttr::MaxW);
    push!(s.max_size.height, StyleAttr::MaxH);

    // Spacing
    if let (Some(w), Some(h)) = (s.gap.width, s.gap.height) {
        let (w, h) = (DefiniteLength::from(w), DefiniteLength::from(h));
        if w == h {
            res.push(StyleAttr::Gap(w));
        }
    }
    let m = &s.margin;
    push_sides::<_, Length>(
        res,
        [m.top, m.right, m.bottom, m.left],
        StyleAttr::M,
        [StyleAttr::Mt, StyleAttr::Mr, StyleAttr::Mb, StyleAttr::Ml],
    );
    let p = &s.padding;
    push_sides::<_, DefiniteLength>(
        res,
        [p.top, p.right, p.bottom, p.left],
        StyleAttr::P,
        [StyleAttr::Pt, StyleAttr::Pr, StyleAttr::Pb, StyleAttr::Pl],
    );

    // Position
    let i = &s.inset;
    push_sides::<_, Length>(
        res,
        [i.top, i.right, i.bottom, i.left],
        StyleAttr::Inset,
        [
            StyleAttr::Top,
            StyleAttr::Right,
            StyleAttr::Bottom,
            StyleAttr::Left,
        ],
    );

    // Border
    let b = &s.border_widths;
    push_sides::<_, AbsoluteLength>(
        res,
        [b.top, b.right, b.bottom, b.left],
        StyleAttr::Border,
        [
            StyleAttr::BorderT,
            StyleAttr::BorderR,
            StyleAttr::BorderB,
            StyleAttr::BorderL,
        ],
    );
    push!(s.border_color, StyleAttr::BorderColor);
    if s.border_style == Some(gpui::BorderStyle::Dashed) {
        res.push(StyleAttr::BorderDashed);
    }
    let c = &s.corner_radii;
    push_sides::<_, AbsoluteLength>(
        res,
        [c.top_left, c.top_right, c.bottom_left, c.bottom_right],
        StyleAttr::Rounded,
        [
            StyleAttr::RoundedTl,
            StyleAttr::RoundedTr,
            StyleAttr::RoundedBl,
            StyleAttr::RoundedBr,
        ],
    );

    // Effects
    push!(s.opacity, StyleAttr::Opacity);

    // Display and flex
    match s.display {
        Some(gpui::Display::Block) => res.push(StyleAttr::Block),
        Some(gpui::Display::Flex) => res.push(StyleAttr::Flex),
        Some(gpui::Display::Grid) => res.push(StyleAttr::Grid),
        Some(gpui::Display::None) => res.push(StyleAttr::Hidden),
        _ => {}
    }
    push!(s.flex_direction, StyleAttr::FlexDirection);
    push!(s.flex_wrap, StyleAttr::FlexWrap);
    push!(s.flex_basis, StyleAttr::FlexBasis);
    push!(s.flex_grow, StyleAttr::FlexGrow);
    push!(s.flex_shrink, StyleAttr::FlexShrink);
    push!(s.justify_content, StyleAttr::JustifyContent);
    push!(s.align_content, StyleAttr::AlignContent);
    push!(s.align_items, StyleAttr::AlignItems);
    push!(s.align_self, StyleAttr::AlignSelf);
    push!(s.grid_cols, StyleAttr::GridCols);
    push!(s.grid_rows, StyleAttr::GridRows);

    // Text
    if let Some(t) = &s.text {
        push!(t.color, StyleAttr::Fg);
        push!(t.background_color, StyleAttr::TextBg);
        push!(
            t.font_family.as_ref().map(|f| f.to_string()),
            StyleAttr::FontFamily
        );
        push!(t.font_size, StyleAttr::FontSize);
        push!(t.line_height, StyleAttr::LineHeight);
        push!(t.font_weight.map(|w| w.0), StyleAttr::FontWeight);
        push!(t.font_style, StyleAttr::FontStyle);
        push!(t.underline.clone(), StyleAttr::Underline);
        push!(t.strikethrough.clone(), StyleAttr::Strikethrough);
        push!(t.text_align, StyleAttr::TextAlign);
        push!(t.line_clamp, StyleAttr::LineClamp);
        match t.white_space {
            Some(gpui::WhiteSpace::Normal) => res.push(StyleAttr::WhitespaceNormal),
            Some(gpui::WhiteSpace::Nowrap) => res.push(StyleAttr::WhitespaceNowrap),
            None => {}
        }
        if let Some(gpui::TextOverflow::Truncate(m)) = &t.text_overflow {
            res.push(StyleAttr::TextOverflow(TextOverflow::Truncate(
                m.to_string(),
            )));
        }
    }

    // Cursor and debug
    // push!(s.mouse_cursor, StyleAttr::Cursor);
    // if s.debug == Some(true) {
    //     res.push(StyleAttr::Debug);
    // }
    // if s.debug_below == Some(true) {
    //     res.push(StyleAttr::DebugBelow);
    // }
}
