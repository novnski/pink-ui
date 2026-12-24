//! Trigger Chip: the `pink-trigger-chip` package (`components/trigger-chip`),
//! PINK's composer controls-row chip as a single-GPUI package the app pins
//! (UI rethink decision 54). The gallery compiles the package's own source
//! here, unchanged, against its GPUI; PINK compiles the same file against
//! its patched one. This module adds only the story.

#[allow(dead_code)]
mod package {
    include!("../../components/trigger-chip/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, IntoElement, Role, SharedString, Window, div, prelude::*, px, svg};

use crate::{
    pink::{self, Pink},
    story,
};

pub const NAME: &str = "Trigger Chip";
pub const DESCRIPTION: &str =
    "A quiet trigger with icon, label, optional badge and suffix, plus a compact icon-only form.";

const ICON_DEEP: &str = "icons/chat-composer/brain.svg";
const ICON_BOLT: &str = "icons/chat-composer/bolt-fast.svg";
const ICON_SHIELD_CHECK: &str = "icons/chat-composer/shield-check.svg";

/// One chip drawn by the package with the kit's tokens (`hovered` shows the
/// wash a pointer would fade in).
#[allow(clippy::too_many_arguments)]
pub fn chip(
    id: &str,
    glyph: &'static str,
    tint: Option<gpui::Hsla>,
    label: Option<&str>,
    suffix: Option<&str>,
    fast: bool,
    attention: bool,
    hovered: bool,
    t: &Pink,
) -> gpui::Stateful<gpui::Div> {
    let units = Units::Pixels;
    let text = if hovered { t.text } else { t.text.opacity(0.9) };
    trigger_chip(
        SharedString::from(id.to_string()),
        TriggerChipContent {
            icon: Some(
                svg()
                    .path(glyph)
                    .flex_none()
                    .size(units.len(ICON))
                    .text_color(tint.unwrap_or(t.text_muted))
                    .into_any_element(),
            ),
            attention: attention.then_some(t.warning),
            label: label.map(|l| ChipLabel::Text(SharedString::from(l.to_string()))),
            badge: fast.then(|| {
                svg()
                    .path(ICON_BOLT)
                    .flex_none()
                    .size(units.len(BADGE))
                    .text_color(text)
                    .into_any_element()
            }),
            suffix: suffix.map(|s| SharedString::from(s.to_string())),
            icon_only: label.is_none(),
        },
        &TriggerChipStyle {
            units,
            label: text,
            suffix: t.readable_muted(0.7),
            wash: if hovered {
                t.element_hover
            } else {
                gpui::transparent_black()
            },
        },
    )
}

#[derive(Default)]
struct Demo {
    open: Option<usize>,
    quality: usize,
    visibility: usize,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("chip-demo", cx, |_, _| Demo::default());
        let (open, quality, visibility) = {
            let d = state.read(cx);
            (d.open, d.quality, d.visibility)
        };
        let quality_options = ["Balanced", "Detailed", "Quick"];
        let visibility_options = ["Private", "Team"];
        let make = |index, icon: &'static str, label: &str, suffix: Option<&str>| {
            let state = state.clone();
            pink::trigger_chip_with(
                format!("demo-chip-{index}"),
                TriggerChipContent {
                    icon: Some(
                        svg()
                            .path(icon)
                            .size(Units::Pixels.len(ICON))
                            .text_color(t.readable_muted(0.9))
                            .into_any_element(),
                    ),
                    attention: None,
                    label: Some(ChipLabel::Text(label.to_string().into())),
                    badge: None,
                    suffix: suffix.map(|s| SharedString::from(s.to_string())),
                    icon_only: false,
                },
                true,
                open == Some(index),
                &t,
            )
            .aria_label(label.to_string())
            .on_click(move |_, _, cx| {
                state.update(cx, |d, cx| {
                    d.open = if d.open == Some(index) {
                        None
                    } else {
                        Some(index)
                    };
                    cx.notify();
                })
            })
        };
        let mut choices = pink::popover_card(&t).w_full();
        let ring = t.focus_ring();
        if let Some(index) = open {
            let options: &[&str] = if index == 0 {
                &quality_options
            } else {
                &visibility_options
            };
            for (i, label) in options.iter().enumerate() {
                let state = state.clone();
                choices = choices.child(
                    pink::menu_row(
                        format!("chip-option-{index}-{i}"),
                        if index == 0 {
                            i == quality
                        } else {
                            i == visibility
                        },
                        &t,
                    )
                    .role(Role::Button)
                    .aria_label(*label)
                    .aria_selected(if index == 0 {
                        i == quality
                    } else {
                        i == visibility
                    })
                    .tab_index(0)
                    .focus_visible(move |style| pink::focus_ring(style, ring))
                    .on_key_down(pink::swallow_activation_key)
                    .child(*label)
                    .on_click(move |_, _, cx| {
                        state.update(cx, |d, cx| {
                            if index == 0 {
                                d.quality = i;
                            } else {
                                d.visibility = i;
                            }
                            d.open = None;
                            cx.notify();
                        })
                    }),
                );
            }
        }
        let close = state.clone();
        pink::section_card(&t)
            .w_full()
            .max_w(px(380.0))
            .p(px(16.0))
            .gap(px(12.0))
            .id("chip-preview")
            .on_key_down(move |event, _, cx| {
                if event.keystroke.key == "escape" {
                    close.update(cx, |d, cx| {
                        d.open = None;
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            })
            .child(div().text_color(t.text).child("Export settings"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(make(
                        0,
                        ICON_DEEP,
                        "Quality",
                        Some(quality_options[quality]),
                    ))
                    .child(make(
                        1,
                        ICON_SHIELD_CHECK,
                        visibility_options[visibility],
                        None,
                    )),
            )
            .when(open.is_some(), |el| el.child(choices))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(t.readable_muted(0.9))
                    .child(format!(
                        "{} quality, {} export",
                        quality_options[quality], visibility_options[visibility]
                    )),
            )
    })
}
