use super::Comp;
use super::prelude::*;
use crate::actions;

pub const KEY_CONTEXT: &str = "Mux";

const STEP: f32 = 0.05;
const MIN_RATIO: f32 = 0.1;
const MAX_RATIO: f32 = 0.9;

const BG: u32 = 0x11111b;
const PANE_BG: u32 = 0x1e1e2e;
const TEXT: u32 = 0xcdd6f4;
const BORDER: u32 = 0x45475a;
const FOCUSED_BORDER: u32 = 0x89b4fa;

#[derive(Debug, Clone)]
enum Node {
    Pane(usize),
    Split {
        axis: Axis,
        ratio: f32,
        a: Box<Self>,
        b: Box<Self>,
    },
}

impl Node {
    fn bounds(&self, bounds: Bounds<f32>, out: &mut Vec<(usize, Bounds<f32>)>) {
        match self {
            Self::Pane(id) => out.push((*id, bounds)),
            Self::Split { axis, ratio, a, b } => {
                let Bounds { origin, size: s } = bounds;

                let (first, second, offset) = match axis {
                    Axis::Horizontal => (
                        size(s.width * ratio, s.height),
                        size(s.width * (1. - ratio), s.height),
                        point(s.width * ratio, 0.),
                    ),
                    Axis::Vertical => (
                        size(s.width, s.height * ratio),
                        size(s.width, s.height * (1. - ratio)),
                        point(0., s.height * ratio),
                    ),
                };

                a.bounds(Bounds::new(origin, first), out);
                b.bounds(Bounds::new(origin + offset, second), out);
            }
        }
    }

    fn split(&mut self, target: usize, axis: Axis, id: usize) -> bool {
        match self {
            Self::Pane(current) if *current == target => {
                *self = Self::Split {
                    axis,
                    ratio: 0.5,
                    a: Box::new(Self::Pane(target)),
                    b: Box::new(Self::Pane(id)),
                };
                true
            }
            Self::Pane(_) => false,
            Self::Split { a, b, .. } => a.split(target, axis, id) || b.split(target, axis, id),
        }
    }

    fn remove(self, target: usize) -> Option<Self> {
        match self {
            Self::Pane(id) => (id != target).then_some(self),
            Self::Split { axis, ratio, a, b } => match (a.remove(target), b.remove(target)) {
                (Some(a), Some(b)) => Some(Self::Split {
                    axis,
                    ratio,
                    a: Box::new(a),
                    b: Box::new(b),
                }),
                (a, b) => a.or(b),
            },
        }
    }

    fn contains(&self, target: usize) -> bool {
        match self {
            Self::Pane(id) => *id == target,
            Self::Split { a, b, .. } => a.contains(target) || b.contains(target),
        }
    }

    fn resize(&mut self, target: usize, axis: Axis, delta: f32, outward: bool) -> bool {
        let Self::Split {
            axis: split_axis,
            ratio,
            a,
            b,
        } = self
        else {
            return false;
        };

        let in_a = a.contains(target);
        let child = if in_a { a } else { b };

        if child.resize(target, axis, delta, outward) {
            return true;
        }

        if *split_axis == axis && (!outward || in_a == (delta > 0.)) {
            *ratio = (*ratio + delta).clamp(MIN_RATIO, MAX_RATIO);
            return true;
        }

        false
    }

    fn render(&self, focused: usize, cx: &mut Context<Mux>) -> AnyElement {
        match self {
            Self::Pane(id) => {
                let id = *id;

                div()
                    .id(("pane", id))
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .p_2()
                    .border_1()
                    .border_color(rgb(if id == focused {
                        FOCUSED_BORDER
                    } else {
                        BORDER
                    }))
                    .bg(rgb(PANE_BG))
                    .text_color(rgb(TEXT))
                    .child(format!("pane {id}"))
                    .on_click(cx.listener(move |manager, _, _, cx| {
                        manager.focused = id;
                        cx.notify();
                    }))
                    .into_any_element()
            }
            Self::Split { axis, ratio, a, b } => {
                let cell = |child: AnyElement, share: f32| {
                    let cell = div().flex().min_w_0().min_h_0().child(child);

                    match axis {
                        Axis::Horizontal => cell.w(relative(share)).h_full(),
                        Axis::Vertical => cell.h(relative(share)).w_full(),
                    }
                };

                let split = div().flex().flex_1().min_w_0().min_h_0();

                match axis {
                    Axis::Horizontal => split.flex_row(),
                    Axis::Vertical => split.flex_col(),
                }
                .child(cell(a.render(focused, cx), *ratio))
                .child(cell(b.render(focused, cx), 1. - ratio))
                .into_any_element()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Mux {
    focus: FocusHandle,

    root: Node,
    focused: usize,
    next_id: usize,
    panes: Vec<(usize, Bounds<f32>)>,
}

impl Mux {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            root: Node::Pane(0),
            focused: 0,
            next_id: 1,
            focus: cx.focus_handle(),
            panes: vec![],
        }
    }

    fn layout(&mut self) -> &[(usize, Bounds<f32>)] {
        self.panes.clear();

        self.root
            .bounds(Bounds::new(point(0., 0.), size(1., 1.)), &mut self.panes);

        &self.panes
    }

    fn neighbor(&mut self, step: isize) -> usize {
        let focused = self.focused;
        let panes = self.layout();

        if panes.is_empty() {
            return focused;
        }

        let index = panes.iter().position(|(id, _)| *id == focused).unwrap_or(0) as isize;

        panes[(index + step).rem_euclid(panes.len() as isize) as usize].0
    }

    fn split(&mut self, axis: Axis, cx: &mut Context<Self>) {
        let id = self.next_id;

        if self.root.split(self.focused, axis, id) {
            self.focused = id;
            self.next_id += 1;
            cx.notify();
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        let next = self.neighbor(-1);

        match std::mem::replace(&mut self.root, Node::Pane(0)).remove(self.focused) {
            Some(root) => {
                self.root = root;
                self.focused = next;
                cx.notify();
            }
            None => cx.quit(),
        }
    }

    fn focus_step(&mut self, step: isize, cx: &mut Context<Self>) {
        self.focused = self.neighbor(step);
        cx.notify();
    }

    fn focus_dir(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let focused = self.focused;
        let panes = self.layout();

        let Some((_, current)) = panes.iter().find(|(id, _)| *id == focused) else {
            return;
        };

        let center = current.center();

        let probe = point(
            (center.x + dx * (current.size.width / 2. + f32::EPSILON)).rem_euclid(1.),
            (center.y + dy * (current.size.height / 2. + f32::EPSILON)).rem_euclid(1.),
        );

        if let Some((id, _)) = panes.iter().find(|(_, bounds)| bounds.contains(&probe)) {
            self.focused = *id;
            cx.notify();
        }
    }

    fn resize(&mut self, axis: Axis, delta: f32, cx: &mut Context<Self>) {
        if self.root.resize(self.focused, axis, delta, true)
            || self.root.resize(self.focused, axis, delta, false)
        {
            cx.notify();
        }
    }
}

impl super::Comp for Mux {
    type Action = actions::Mux;

    impl_comp_focusable!();

    impl_comp_action!(|self, a, _w, cx| match a {
        Self::Action::Resize { direction, percent } => {
            let step = percent.unwrap_or(STEP);
            match direction {
                actions::Direction::Left => self.resize(Axis::Horizontal, -step, cx),
                actions::Direction::Right => self.resize(Axis::Horizontal, step, cx),
                actions::Direction::Up => self.resize(Axis::Vertical, -step, cx),
                actions::Direction::Down => self.resize(Axis::Vertical, step, cx),
            }
        }
        Self::Action::Split(axis) => match axis {
            actions::Axis::Vertical => self.split(Axis::Vertical, cx),
            actions::Axis::Horizontal => self.split(Axis::Horizontal, cx),
        },
        Self::Action::Close => self.close(cx),
        Self::Action::Focus(to) => match to {
            actions::To::Next => self.focus_step(1, cx),
            actions::To::Prev => self.focus_step(-1, cx),
            actions::To::Left => self.focus_dir(-1., 0., cx),
            actions::To::Right => self.focus_dir(1., 0., cx),
            actions::To::Top => self.focus_dir(0., -1., cx),
            actions::To::Bottom => self.focus_dir(0., 1., cx),
        },
    });
}

impl Render for Mux {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::handle_action))
            .flex()
            .size_full()
            .bg(rgb(BG))
            .focus(|s| s.m(px(10.)))
            .child(self.root.render(self.focused, cx))
    }
}
