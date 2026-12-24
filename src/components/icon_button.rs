//! Icon Button: the `pink-icon-button` package (`components/icon-button`),
//! PINK's titlebar icon button as a single-GPUI package the app pins (UI
//! rethink decision 54). The gallery compiles the package's own source here,
//! unchanged, against its GPUI; PINK compiles the same file against its
//! patched one. This module adds only the story.

#[allow(dead_code)]
mod package {
    include!("../../components/icon-button/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, IntoElement, Window, div, prelude::*, px, svg};

use crate::{
    pink::{self, ControlSize, Pink},
    story,
};

pub const NAME: &str = "Icon Button";
pub const DESCRIPTION: &str = "A compact icon-only button with a centered glyph, hover and focus treatment, and size-aware hit area.";

const ICON_SIDEBAR: &str = "icons/settings-page/sidebar-minimalistic-left.svg";
const ICON_BACK: &str = "icons/settings-page/arrow-left.svg";
const ICON_FORWARD: &str = "icons/settings-page/arrow-right.svg";

/// One titlebar button at Interface `scale`, drawn by the package with the
/// kit's tokens (`hovered` shows the wash a pointer would fade in).
pub fn titlebar_button(
    id: String,
    glyph: &'static str,
    hovered: bool,
    enabled: bool,
    scale: f32,
    t: &Pink,
) -> gpui::Stateful<gpui::Div> {
    let glyph = svg()
        .path(glyph)
        .size(px(scaled_icon(ICON_M, scale)))
        .text_color(if enabled {
            t.text_muted
        } else {
            t.disabled_glyph()
        })
        .into_any_element();
    icon_button(
        id,
        glyph,
        &IconButtonStyle {
            size: scaled_control(CONTROL_M, scale),
            radius: RADIUS,
            wash: if hovered && enabled {
                t.glass_hover()
            } else {
                t.glass_hover().opacity(0.0)
            },
            enabled,
        },
    )
}

#[derive(Default)]
struct Demo {
    page: usize,
    sidebar: bool,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("icon-button-demo", cx, |_, _| Demo::default());
        let (page, sidebar) = {
            let d = state.read(cx);
            (d.page, d.sidebar)
        };
        let pages = ["Overview", "Activity", "Details"];
        let panel = state.clone();
        let back = state.clone();
        let forward = state.clone();
        let control = |id, icon, label, enabled| {
            pink::icon_button_enabled(id, icon, ControlSize::Lg, enabled, &t)
                .aria_label(label)
                .tooltip(pink::text_tooltip(label))
                .tooltip_show_delay(pink::layout::TOOLTIP_DELAY)
        };
        pink::section_card(&t)
            .w_full()
            .max_w(px(400.0))
            .child(
                div()
                    .p(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        control("story-sidebar", ICON_SIDEBAR, "Toggle navigation", true).on_click(
                            move |_, _, cx| {
                                panel.update(cx, |d, cx| {
                                    d.sidebar = !d.sidebar;
                                    cx.notify();
                                })
                            },
                        ),
                    )
                    .child(
                        control("story-back", ICON_BACK, "Previous page", page > 0).when(
                            page > 0,
                            |el| {
                                el.on_click(move |_, _, cx| {
                                    back.update(cx, |d, cx| {
                                        d.page = d.page.saturating_sub(1);
                                        cx.notify();
                                    })
                                })
                            },
                        ),
                    )
                    .child(
                        control(
                            "story-forward",
                            ICON_FORWARD,
                            "Next page",
                            page < pages.len() - 1,
                        )
                        .when(page < pages.len() - 1, |el| {
                            el.on_click(move |_, _, cx| {
                                forward.update(cx, |d, cx| {
                                    d.page = (d.page + 1).min(2);
                                    cx.notify();
                                })
                            })
                        }),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_color(t.readable_muted(0.9))
                            .text_size(px(12.0))
                            .child(format!("{} of {}", page + 1, pages.len())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .border_t_1()
                    .border_color(t.separator(true))
                    .when(sidebar, |el| {
                        el.child(
                            div()
                                .w(px(116.0))
                                .flex_none()
                                .p(px(12.0))
                                .border_r_1()
                                .border_color(t.separator(true))
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .children(pages.into_iter().enumerate().map(|(i, label)| {
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(if i == page {
                                            t.text
                                        } else {
                                            t.readable_muted(0.9)
                                        })
                                        .child(label)
                                })),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .p(px(20.0))
                            .h(px(110.0))
                            .flex()
                            .flex_col()
                            .justify_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_color(t.text)
                                    .text_size(px(18.0))
                                    .child(pages[page]),
                            )
                            .child(
                                div()
                                    .text_color(t.readable_muted(0.9))
                                    .text_size(px(12.0))
                                    .child("Use the arrows to navigate."),
                            ),
                    ),
            )
    })
}
