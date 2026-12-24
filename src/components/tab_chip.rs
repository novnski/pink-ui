//! Tab Chip: the `pink-tab-chip` package (`components/tab-chip`), PINK's
//! titlebar tab as a single-GPUI package the app pins (UI rethink decision
//! 54). The gallery compiles the package's own source here, unchanged,
//! against its GPUI; PINK compiles the same file against its patched one.
//! The Tab Bar's strips draw their tabs with it; this module adds only the
//! story.

#[allow(dead_code)]
mod package {
    include!("../../components/tab-chip/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, Hsla, Role, Window, div, prelude::*, px, svg};

use super::tab_bar::{selected_fill, tab_title_color};
use crate::{
    HoverFill,
    pink::{self, FillTier, Pink},
    story,
};

pub const NAME: &str = "Tab Chip";
pub const DESCRIPTION: &str =
    "A compact document tab with stable text weight, truncating title and reserved close control.";

const ICON_CLOSE: &str = "icons/tab-bar/close.svg";
const ICON_FILE: &str = "icons/empty-state/file.svg";

fn glyph(path: &'static str, size: f32, color: Hsla) -> gpui::Svg {
    svg()
        .path(path)
        .size(px(size))
        .flex_none()
        .text_color(color)
}

struct Demo {
    active: usize,
    closed: [bool; 3],
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("tab-chip-demo", cx, |_, _| Demo {
            active: 0,
            closed: [false; 3],
        });
        let (active, closed) = {
            let d = state.read(cx);
            (d.active, d.closed)
        };
        let labels = [
            "Project brief",
            "Quarterly planning and research",
            "Reference notes",
        ];
        let ring = t.focus_ring();
        let mut tabs = div().flex().items_center().gap(px(2.0)).flex_wrap();
        for (i, label) in labels.into_iter().enumerate() {
            if closed[i] {
                continue;
            }
            let selected = active == i;
            let select = state.clone();
            let close = state.clone();
            let id = format!("document-tab-{i}");
            tabs = tabs.child(
                tab(&TabStyle {
                    label: Label::Tab,
                    text: tab_title_color(&t, selected, true),
                    fill: selected.then(|| selected_fill(&t, true)),
                    closable: i != 0,
                    min_width: 120.0,
                    max_width: 160.0,
                })
                .id(id.clone())
                .group(id.clone())
                .w(px(160.0))
                .role(Role::Tab)
                .aria_label(label)
                .aria_selected(selected)
                .tab_index(0)
                .focus_visible(move |style| pink::focus_ring(style, ring))
                .when(!selected, |el| {
                    el.hover_wash(id.clone(), t.fill(FillTier::Tertiary))
                })
                .tooltip(pink::text_tooltip(label))
                .on_key_down(pink::swallow_activation_key)
                .on_click(move |_, _, cx| {
                    select.update(cx, |d, cx| {
                        d.active = i;
                        cx.notify();
                    })
                })
                .child(glyph(
                    ICON_FILE,
                    HARNESS_MARK,
                    t.readable_icon(t.readable_muted(0.9)),
                ))
                .child(title(label).flex_1())
                .when(i != 0, |el| {
                    el.child(
                        close_slot(id, true)
                            .id(format!("document-close-{i}"))
                            .role(Role::Button)
                            .aria_label(format!("Close {label}"))
                            .tab_index(0)
                            .focus_visible(move |style| pink::focus_ring(style, ring))
                            .hover_wash(format!("document-close-{i}"), t.fill(FillTier::Secondary))
                            .on_key_down(pink::swallow_activation_key)
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                close.update(cx, |d, cx| {
                                    d.closed[i] = true;
                                    if d.active == i {
                                        d.active = 0;
                                    }
                                    cx.notify();
                                });
                            })
                            .child(glyph(
                                ICON_CLOSE,
                                CLOSE_GLYPH,
                                t.readable_icon(t.readable_muted(0.9)),
                            )),
                    )
                }),
            );
        }
        let restore = state.clone();
        pink::section_card(&t).w_full().max_w(px(520.0)).p(px(10.0)).gap(px(12.0))
            .child(tabs)
            .child(div().border_t_1().border_color(t.border).p(px(12.0)).flex().flex_col().gap(px(8.0))
                .child(div().text_color(t.text).text_size(px(16.0)).child(labels[active]))
                .child(div().text_size(px(12.0)).text_color(t.readable_muted(0.9)).child("Select a tab or close a document. Long titles retain a stable width.")))
            .when(closed.iter().any(|closed| *closed), |el| el.child(
                pink::button("document-reset", pink::ButtonKind::Secondary, pink::ControlSize::Md, &t).child("Restore closed tabs")
                    .on_click(move |_, _, cx| restore.update(cx, |d, cx| { d.closed = [false;3]; cx.notify(); }))))
    })
}
