//! Switch: the `pink-switch` package (`components/switch`), PINK's toggle
//! switch as a single-GPUI package the app pins (UI rethink decision 54).
//! The gallery compiles the package's own source here, unchanged, against
//! its GPUI; PINK compiles the same file against its patched one. The kit's
//! `pink::toggle_switch` (and so `switch_control`) draws through it. This
//! module adds only the story.

#[allow(dead_code)]
mod package {
    include!("../../components/switch/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, Window, prelude::*, px};

use crate::{
    pink::{self, Pink},
    story,
};

pub const NAME: &str = "Switch";
pub const DESCRIPTION: &str = "A two-state switch with a sliding thumb, semantic selected track and host-controlled animation.";

struct Demo {
    notifications: bool,
    sync: bool,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("switch-demo", cx, |_, _| Demo {
            notifications: false,
            sync: true,
        });
        let (notifications, sync) = {
            let state = state.read(cx);
            (state.notifications, state.sync)
        };
        let notify = state.clone();
        let sync_state = state.clone();
        pink::section_card(&t)
            .w_full()
            .max_w(px(420.0))
            .child(pink::section_header("Preferences", None, &t))
            .child(
                pink::card_row(true, &t)
                    .child(pink::row_text(
                        "Notifications",
                        Some(if notifications { "Enabled" } else { "Paused" }.into()),
                        &t,
                    ))
                    .child(
                        pink::row_controls().child(
                            pink::switch_control(
                                "demo-notifications",
                                "Notifications",
                                notifications,
                                &t,
                            )
                            .on_click(move |_, _, cx| {
                                notify.update(cx, |d, cx| {
                                    d.notifications = !d.notifications;
                                    cx.notify();
                                })
                            }),
                        ),
                    ),
            )
            .child(
                pink::card_row(false, &t)
                    .child(pink::row_text(
                        "Sync across devices",
                        Some(
                            if sync {
                                "Changes sync automatically"
                            } else {
                                "Keep changes on this device"
                            }
                            .into(),
                        ),
                        &t,
                    ))
                    .child(
                        pink::row_controls().child(
                            pink::switch_control("demo-sync", "Sync across devices", sync, &t)
                                .on_click(move |_, _, cx| {
                                    sync_state.update(cx, |d, cx| {
                                        d.sync = !d.sync;
                                        cx.notify();
                                    })
                                }),
                        ),
                    ),
            )
            .child(
                pink::card_row(false, &t)
                    .child(pink::row_text(
                        "Background updates",
                        Some("Managed by your organization".into()),
                        &t,
                    ))
                    .child(pink::row_controls().child(pink::switch_control_disabled(
                        "demo-background",
                        "Background updates",
                        false,
                        "Managed by your organization",
                        &t,
                    ))),
            )
    })
}
