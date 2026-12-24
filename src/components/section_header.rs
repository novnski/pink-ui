//! Section Header: the `pink-section-header` package
//! (`components/section-header`), PINK's sidebar section and shelf headers
//! as a single-GPUI package the app pins (UI rethink decision 54). The
//! gallery compiles the package's own source here, unchanged, against its
//! GPUI; PINK compiles the same file against its patched one. The Sidebar
//! draws its group and shelf headers with it; this module adds only the
//! story.

#[allow(dead_code)]
mod package {
    include!("../../components/section-header/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, Hsla, Role, Window, div, prelude::*, px, svg};

use crate::{
    HoverFill,
    pink::{self, FillTier, Pink},
    story,
};

pub const NAME: &str = "Section Header";
pub const DESCRIPTION: &str =
    "A group heading with disclosure, optional icon and count, aligned with the surrounding rows.";

const ICON_CHEVRON: &str = "icons/sidebar/alt-arrow-right.svg";
const ICON_DOWN: &str = "icons/sidebar/alt-arrow-down.svg";
const ICON_CHECK: &str = "icons/sidebar/check.svg";
const ICON_ARCHIVE: &str = "icons/sidebar/archive-minimalistic.svg";

fn glyph(path: &'static str, size: f32, color: Hsla) -> gpui::Svg {
    svg()
        .path(path)
        .size(ui_rems(size))
        .flex_none()
        .text_color(color)
}

struct Demo {
    open: [bool; 3],
}
pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let scale = pink::ui_scale(cx);
        let state = window.use_keyed_state("section-header-demo", cx, |_, _| Demo {
            open: [true, false, false],
        });
        let open = state.read(cx).open;
        let ring = t.focus_ring();
        let groups = [
            (
                "Pinned",
                None,
                &["Project brief", "Reference collection"][..],
            ),
            (
                "Completed",
                Some(ICON_CHECK),
                &["Homepage layout", "Icon set"][..],
            ),
            ("Archived", Some(ICON_ARCHIVE), &["Initial sketches"][..]),
        ];
        let mut body = div().flex().flex_col().gap(px(4.0));
        for (index, (label, icon, rows)) in groups.into_iter().enumerate() {
            let d = state.clone();
            let key = format!("story-section-{index}");
            let chevron = glyph(
                if open[index] { ICON_DOWN } else { ICON_CHEVRON },
                CHEVRON,
                t.readable_icon(t.readable_muted(0.85)),
            );
            let header = if let Some(mark) = icon {
                shelf_header(scale)
                    .text_color(t.readable_muted(0.9))
                    .child(mark_slot().child(glyph(
                        mark,
                        SHELF_GLYPH,
                        t.readable_icon(t.readable_muted(0.85)),
                    )))
                    .child(shelf_label(label))
                    .child(
                        shelf_count(t.readable_muted(0.85))
                            .font_features(pink::tabular_figures())
                            .child(rows.len().to_string()),
                    )
                    .child(trailing_chevron().child(chevron))
            } else {
                disclosure_header(scale)
                    .child(disclosure_label(t.text, label))
                    .child(div().flex_1())
                    .child(chevron)
            };
            body = body
                .child(
                    header
                        .id(key.clone())
                        .role(Role::Button)
                        .aria_label(label)
                        .aria_expanded(open[index])
                        .tab_index(0)
                        .focus_visible(move |style| pink::focus_ring(style, ring))
                        .hover_wash(key, t.fill(FillTier::Tertiary))
                        .on_key_down(pink::swallow_activation_key)
                        .on_click(move |_, _, cx| {
                            d.update(cx, |demo, cx| {
                                demo.open[index] = !demo.open[index];
                                cx.notify();
                            })
                        }),
                )
                .when(open[index], |el| {
                    el.children(rows.iter().map(|label| {
                        div()
                            .pl(px(28.0))
                            .py(px(5.0))
                            .text_color(t.readable_muted(0.9))
                            .text_size(ui_rems(12.0))
                            .child(*label)
                    }))
                });
        }
        pink::section_card(&t)
            .w_full()
            .max_w(px(300.0))
            .p(px(12.0))
            .child(body)
    })
}
