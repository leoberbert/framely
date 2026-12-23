//! Procedural icons for the editor toolbar that are not part of `ui::Icon`.
//! Same 16-unit design grid and line style as `Ui::icon`; drawn only with public `Ui` primitives.

use crate::ui::{Icon, Ui};
use macroquad::prelude::Color;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TbIcon {
    Base(Icon),
    ZoomIn,
    ZoomOut,
    Zoom,
    Hand,
    Caption,
    Edge,
    Spotlight,
    Paint([u8; 3]),
    Cut,
    Paste,
    Print,
    Plus,
    Chevron,
}

const HAND: [[f32; 4]; 9] = [
    [-4.0, 2.0, -4.0, -4.5],
    [-1.3, 0.0, -1.3, -7.0],
    [1.4, 0.0, 1.4, -7.0],
    [4.1, 0.0, 4.1, -5.5],
    [6.6, 2.0, 6.6, -2.5],
    [6.6, 2.0, 4.0, 7.0],
    [4.0, 7.0, -2.0, 7.0],
    [-2.0, 7.0, -7.0, 0.5],
    [-7.0, 0.5, -4.0, 2.0],
];

/// What the hand tool would do now, shown in place of the mouse pointer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HandPointer {
    Enlarge,
    Reduce,
    Move,
}

/// Pointer of the hand tool centred on `(x, y)`: black with a thin light edge, so it
/// also shows on dark pictures.
pub fn draw_pointer(ui: &Ui, pointer: HandPointer, x: f32, y: f32) {
    let edge = Color::new(1.0, 1.0, 1.0, 0.85);
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    for (t, c) in [(4.0, edge), (2.2, black)] {
        let l = |x1: f32, y1: f32, x2: f32, y2: f32| ui.line(x + x1, y + y1, x + x2, y + y2, t, c);
        if pointer == HandPointer::Move {
            for [x1, y1, x2, y2] in HAND {
                l(x1 * 1.5, y1 * 1.5, x2 * 1.5, y2 * 1.5);
            }
            continue;
        }
        ui.circle_line(x, y, 9.0, t, c);
        l(6.8, 6.8, 14.0, 14.0);
        l(-4.0, 0.0, 4.0, 0.0);
        if pointer == HandPointer::Enlarge {
            l(0.0, -4.0, 0.0, 4.0);
        }
    }
}

pub fn draw(ui: &Ui, icon: TbIcon, cx: f32, cy: f32, size: f32, c: Color) {
    let u = size / 16.0;
    let t = (1.4 * u).max(1.0);
    let acc = ui.theme.accent;
    let l = |x1: f32, y1: f32, x2: f32, y2: f32, col: Color| {
        ui.line(cx + x1 * u, cy + y1 * u, cx + x2 * u, cy + y2 * u, t, col)
    };
    let r = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        l(x, y, x + w, y, col);
        l(x + w, y, x + w, y + h, col);
        l(x + w, y + h, x, y + h, col);
        l(x, y + h, x, y, col);
    };
    match icon {
        TbIcon::Base(i) => ui.icon(i, cx, cy, size, c, false),
        TbIcon::ZoomIn | TbIcon::ZoomOut | TbIcon::Zoom => {
            ui.circle_line(cx - 1.5 * u, cy - 1.5 * u, 5.0 * u, t, c);
            l(2.0, 2.0, 7.0, 7.0, c);
            if icon != TbIcon::Zoom {
                l(-4.0, -1.5, 1.0, -1.5, acc);
            }
            if icon == TbIcon::ZoomIn {
                l(-1.5, -4.0, -1.5, 1.0, acc);
            }
        }
        TbIcon::Hand => {
            for [x1, y1, x2, y2] in HAND {
                l(x1, y1, x2, y2, c);
            }
        }
        TbIcon::Caption => {
            r(-7.0, -6.0, 14.0, 12.0, c);
            l(-4.0, -2.0, 4.0, -2.0, acc);
            l(-4.0, 1.5, 2.0, 1.5, acc);
        }
        TbIcon::Edge => {
            r(-6.0, -6.0, 12.0, 12.0, c);
            l(2.0, 6.0, 4.0, 3.5, acc);
            l(4.0, 3.5, 6.0, 5.0, acc);
            l(-6.0, -2.0, -3.5, -3.5, acc);
            l(-3.5, -3.5, -2.0, -6.0, acc);
        }
        TbIcon::Spotlight => {
            r(-7.0, -6.0, 14.0, 12.0, c);
            ui.circle_line(cx, cy, 3.5 * u, t, acc);
        }
        TbIcon::Paint(col) => {
            let fill = Color::from_rgba(col[0], col[1], col[2], 255);
            ui.rect(cx - 7.0 * u, cy - 6.0 * u, 14.0 * u, 12.0 * u, fill);
            r(-7.0, -6.0, 14.0, 12.0, c);
        }
        TbIcon::Cut => {
            ui.circle_line(cx - 3.0 * u, cy + 4.5 * u, 2.4 * u, t, c);
            ui.circle_line(cx + 3.0 * u, cy + 4.5 * u, 2.4 * u, t, c);
            l(-3.0, 2.5, 3.5, -7.0, acc);
            l(3.0, 2.5, -3.5, -7.0, acc);
        }
        TbIcon::Paste => {
            r(-6.0, -6.0, 12.0, 13.0, c);
            r(-3.0, -8.0, 6.0, 3.0, acc);
        }
        TbIcon::Print => {
            r(-7.0, -2.0, 14.0, 7.0, c);
            r(-4.0, -7.0, 8.0, 5.0, acc);
            l(-4.0, 2.5, 4.0, 2.5, c);
        }
        TbIcon::Plus => {
            l(-5.0, 0.0, 5.0, 0.0, c);
            l(0.0, -5.0, 0.0, 5.0, c);
        }
        TbIcon::Chevron => {
            l(-3.5, -1.5, 0.0, 2.0, c);
            l(0.0, 2.0, 3.5, -1.5, c);
        }
    }
}
