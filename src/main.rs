#![allow(warnings)]
use gpui::{
    App, AppContext, Application, AsyncWindowContext, Bounds, KeyBinding, WeakEntity, WindowBounds,
    WindowOptions, px, size,
};

// /// Style of the PathBuilder
// pub enum PathStyle {
//     /// Stroke style
//     Stroke(StrokeOptions),
//     /// Fill style
//     Fill(FillOptions),
// }

use crate::comps::Comp;
mod actions;
mod api;
mod comps;
mod config;
mod models;
mod state;
mod ui_schema;

struct EntityInfo {}

async fn background(root: WeakEntity<comps::Root>, cx: &mut AsyncWindowContext) {
    let mut n = 0;
    loop {
        root.update_in(cx, |this, w, cx| {
            this.chart.update(cx, |this, cx| {
                this.handle_action(&actions::Chart::Update, w, cx);
            });
            // this.mux.swap(0, 1);

            // this.apply_attrs_on_style(&mut vec![ui_schema::style::StyleAttr::Opacity(
            //     if n % 2 == 0 { 0.5 } else { 1. },
            // )]);

            cx.notify();
        });
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1500))
            .await;

        n += 1;
    }
}

fn main() -> anyhow::Result<()> {
    Application::new().run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new(
                "ctrl-b v",
                actions::Mux::Split(actions::Axis::Horizontal),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b s",
                actions::Mux::Split(actions::Axis::Vertical),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b n",
                actions::Mux::Focus(actions::To::Next),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b p",
                actions::Mux::Focus(actions::To::Prev),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b h",
                actions::Mux::Focus(actions::To::Left),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b l",
                actions::Mux::Focus(actions::To::Right),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b k",
                actions::Mux::Focus(actions::To::Top),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b j",
                actions::Mux::Focus(actions::To::Bottom),
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b H",
                actions::Mux::Resize {
                    direction: actions::Direction::Left,
                    percent: None,
                },
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b L",
                actions::Mux::Resize {
                    direction: actions::Direction::Right,
                    percent: None,
                },
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b K",
                actions::Mux::Resize {
                    direction: actions::Direction::Up,
                    percent: None,
                },
                Some("Mux"),
            ),
            KeyBinding::new(
                "ctrl-b J",
                actions::Mux::Resize {
                    direction: actions::Direction::Down,
                    percent: None,
                },
                Some("Mux"),
            ),
            #[cfg(target_os = "macos")]
            KeyBinding::new("ctrl-super-f", actions::Win::ToggleFullscreen, None),
        ]);

        let bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |w, cx| {
                let root = cx.new(|cx| {
                    let root = comps::Root::new(cx);
                    if let Some(focus_handle) = root.focus_handle() {
                        w.focus(focus_handle);
                    }
                    cx.spawn_in(w, async move |this, w| background(this, w).await)
                        .detach();
                    root
                });
                root
            },
        )
        .unwrap();

        cx.activate(true);
    });

    return Ok(());
}

// TODO: layout for charts
// let s = schemars::schema_for!(style::StyleAttr);
// println!("{}", serde_json::to_string_pretty(&s).unwrap());
//
// return Ok(());
//
// let lua = mlua::Lua::new();
// let s = State::default();
//
// lua.globals().set("S", lua.to_value(&s).unwrap()).unwrap();
//
// lua.load("function plus() S.val1 = S.val1 + 1 end")
//     .exec()
//     .unwrap();
//
// lua.load("S.val1 = S.val1 + 10").exec().unwrap();
//
// let value: Value = lua.globals().get("S").unwrap();
// let state: State = lua.from_value(value).unwrap();
//
// lua.load("S.val1 = S.val1 + 10").exec().unwrap();
//
// let value: Value = lua.globals().get("S").unwrap();
// let state: State = lua.from_value(value).unwrap();
//
// lua.load("S.val1 = S.val1 + 10").exec().unwrap();
// lua.load("plus()").exec().unwrap();
//
// let value: Value = lua.globals().get("S").unwrap();
// let state: State = lua.from_value(value).unwrap();
//
// println!("{state:?}");
//
// return Ok(());
