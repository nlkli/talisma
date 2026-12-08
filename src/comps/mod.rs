mod prelude {
    pub use crate::models::color::Color;
    pub use crate::{impl_comp_action, impl_comp_focusable, impl_comp_stylable};
    pub use gpui::prelude::*;
    pub use gpui::{
        Action, PathBuilder, AnyElement, Axis, BorderStyle, Bounds, Context, Entity, FocusHandle, Hsla, Pixels,
        Rgba, ScrollWheelEvent, ShapedLine, StyleRefinement, TextRun, Window, canvas, div, fill,
        point, px, quad, relative, rgb, size, transparent_black, transparent_white,
    };
}

mod chart;
mod mux;
mod root;

pub use chart::*;
pub use mux::*;
pub use root::*;

use crate::actions;
use crate::ui_schema;
use prelude::*;

// TODO: impl comp protocol

pub trait Comp: Sized {
    type Action: Action;

    fn is_accept_action(&self) -> bool {
        false
    }

    fn handle_action(&mut self, a: &Self::Action, w: &mut Window, cx: &mut Context<Self>) {}

    fn focus_handle(&self) -> Option<&FocusHandle> {
        None
    }

    fn is_focusable(&self) -> bool {
        false
    }

    fn style(&self) -> Option<&StyleRefinement> {
        None
    }

    fn is_stylable(&self) -> bool {
        false
    }

    fn on_style<F>(&mut self, f: F)
    where
        F: FnOnce(StyleRefinement) -> StyleRefinement,
    {
    }

    fn apply_attrs_on_style(&mut self, attrs: &mut Vec<ui_schema::style::StyleAttr>) {
        self.on_style(|mut style| {
            for attr in attrs.drain(..) {
                style = attr.apply_to(style);
            }
            style
        });
    }

    fn apply_attr_on_style(&mut self, attr: ui_schema::style::StyleAttr) {
        self.on_style(|mut style| {
            style = attr.apply_to(style);
            style
        });
    }
}

#[macro_export]
macro_rules! impl_comp_focusable {
    () => {
        $crate::impl_comp_focusable!(focus);
    };
    ($field:ident) => {
        fn focus_handle(&self) -> Option<&::gpui::FocusHandle> {
            Some(&self.$field)
        }

        fn is_focusable(&self) -> bool {
            true
        }
    };
}

#[macro_export]
macro_rules! impl_comp_stylable {
    () => {
        fn style(&self) -> Option<&StyleRefinement> {
            self.style.as_ref()
        }

        fn on_style<F>(&mut self, f: F)
        where
            F: FnOnce(StyleRefinement) -> StyleRefinement,
        {
            if let Some(style) = self.style.take() {
                self.style = Some(f(style));
            }
        }

        fn is_stylable(&self) -> bool {
            true
        }
    };
}

#[macro_export]
macro_rules! impl_comp_action {
    (|$self:ident, $a:ident, $w:ident, $cx:ident| $body:expr) => {
        fn is_accept_action(&$self) -> bool {
            true
        }

        fn handle_action(
            &mut $self,
            $a: &Self::Action,
            $w: &mut ::gpui::Window,
            $cx: &mut ::gpui::Context<Self>,
        ) {
            $body
        }
    };
}
