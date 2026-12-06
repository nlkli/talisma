use super::Comp;
use super::prelude::*;
use crate::actions;

pub struct Root {
    focus: FocusHandle,
    style: Option<StyleRefinement>,

    pub mux: Vec<Entity<super::Mux>>,
    pub chart: Entity<super::Chart>,
}

impl Root {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mux1 = cx.new(super::Mux::new);
        let mux2 = cx.new(super::Mux::new);

        let chart =
            cx.new(|cx| super::Chart::new(crate::models::ohlcvt::OHLCVT::random_default(), cx));

        Self {
            focus: cx.focus_handle(),
            style: Some(StyleRefinement::default()),

            mux: vec![mux1, mux2],

            chart,
        }
    }
}

impl Comp for Root {
    type Action = actions::Win;

    impl_comp_focusable!();

    impl_comp_action!(|self, a, w, cx| match a {
        Self::Action::Quit => cx.quit(),
        Self::Action::Minimize => w.minimize_window(),
        Self::Action::Zoom => w.zoom_window(),
        Self::Action::ToggleFullscreen => w.toggle_fullscreen(),
        // Self::Action::Title(v) => w.set_window_title(v),
    });

    impl_comp_stylable!();
}

impl gpui::Focusable for Root {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Root {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut el = div()
            .key_context("Win")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::handle_action));

        if let Some(ref style) = self.style {
            el.style().refine(style);
        }

        el = el.flex().flex_col().size_full().p_3().bg(Color::MAGENTA);

        el = el.child(self.chart.clone());

        // for m in self.mux.iter() {
        //     el = el.child(div().flex_1().min_h_0().child(m.clone()))
        // }

        el
    }
}
