//! Menu Card: the `pink-menu-card` package (`components/menu-card`),
//! PINK's floating card, its rows and the chrome around them as a
//! single-GPUI package the app pins (UI rethink decision 54). The gallery
//! compiles the package's own source here, unchanged, against its GPUI;
//! PINK compiles the same file against its patched one. The kit's
//! `pink::menu_heading`, `menu_separator`, `menu_section`,
//! `search_input_frame`, `palette_card`, `kbd_hint`, `key_cap` and
//! `key_hint*` draw with it; this module adds only the story.

#[allow(dead_code)]
mod package {
    include!("../../components/menu-card/src/lib.rs");
}
pub use package::*;

use crate::{
    HoverFill,
    pink::{self, Pink},
    story,
};
use gpui::{AnyView, App, Role, Window, div, prelude::*, px};

pub const NAME: &str = "Menu Card";
pub const DESCRIPTION: &str =
    "A floating menu surface with concentric rows, selection, hover and grouped options.";

#[derive(Default)]
struct Demo {
    selected: usize,
    open: bool,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("menu-card-demo", cx, |_, _| Demo {
            selected: 0,
            open: true,
        });
        let (selected, open) = {
            let d = state.read(cx);
            (d.selected, d.open)
        };
        let options = [
            "Recently modified",
            "Name A to Z",
            "Name Z to A",
            "File size",
        ];
        let toggle = state.clone();
        let close = state.clone();
        let ring = t.focus_ring();
        let mut menu = pink::popover_card(&t)
            .w_full()
            .child(heading(t.readable_muted(0.9), "Sort documents"));
        for (i, label) in options.into_iter().enumerate() {
            let d = state.clone();
            menu = menu.child(
                pink::menu_row_nav(i == selected, false, &t)
                    .id(format!("menu-sort-{i}"))
                    .role(Role::Button)
                    .aria_label(label)
                    .aria_selected(i == selected)
                    .tab_index(0)
                    .focus_visible(move |style| pink::focus_ring(style, ring))
                    .hover_wash(format!("menu-sort-{i}"), t.menu_hover_bg())
                    .on_key_down(pink::swallow_activation_key)
                    .on_click(move |_, _, cx| {
                        d.update(cx, |demo, cx| {
                            demo.selected = i;
                            demo.open = false;
                            cx.notify();
                        })
                    })
                    .child(label),
            );
        }
        div()
            .w_full()
            .max_w(px(300.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .id("menu-preview")
            .on_key_down(move |event, _, cx| {
                if event.keystroke.key == "escape" {
                    close.update(cx, |d, cx| {
                        d.open = false;
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            })
            .child(
                pink::select(
                    "menu-sort-trigger",
                    options[selected],
                    pink::ControlSize::Md,
                    open,
                    &t,
                )
                .aria_label("Sort documents")
                .on_click(move |_, _, cx| {
                    toggle.update(cx, |d, cx| {
                        d.open = !d.open;
                        cx.notify();
                    })
                }),
            )
            .when(open, |el| el.child(menu))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(t.readable_muted(0.9))
                    .child(format!("Sorted by {}", options[selected])),
            )
    })
}
