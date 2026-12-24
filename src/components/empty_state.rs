//! Empty State: the `pink-empty-state` package (`components/empty-state`),
//! PINK's empty and error states as a single-GPUI package the app pins (UI
//! rethink decision 54). The gallery compiles the package's own source here,
//! unchanged, against its GPUI; PINK compiles the same file against its
//! patched one. The Sidebar, Agent Inbox and Decision Inbox draw their empty
//! lists with its note; this module adds only the story: the Browser pane
//! state, a right-rail place with nothing open, the Related place's guide,
//! an empty model list, the sidebar's list notes, the Files surface's
//! states, a document's one-line messages and a list's error note.

#[allow(dead_code)]
mod package {
    include!("../../components/empty-state/src/lib.rs");
}
pub use package::*;

use crate::{
    components::button::Button,
    pink::{self, Pink},
    story,
};
use gpui::{AnyView, App, Role, Window, div, prelude::*, px, svg};

pub const NAME: &str = "Empty State";
pub const DESCRIPTION: &str = "Empty, pending and failed content states with a clear message and relevant next action or retry.";

const ICON_FOLDER: &str = "icons/empty-state/folder.svg";
const ICON_FILE: &str = "icons/empty-state/file.svg";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Scenario {
    #[default]
    Empty,
    NoResults,
    Failed,
}
#[derive(Default)]
struct Demo {
    scenario: Scenario,
    resolved: bool,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("empty-state-demo", cx, |_, _| Demo::default());
        let (scenario, resolved) = {
            let d = state.read(cx);
            (d.scenario, d.resolved)
        };
        let (heading, copy, action_label, result) = match scenario {
            Scenario::Empty => (
                "No documents yet",
                "Create a document to start your collection.",
                "Create document",
                "Untitled document",
            ),
            Scenario::NoResults => (
                "No matching documents",
                "No documents match the current filters. Try clearing them.",
                "Clear filters",
                "Project brief",
            ),
            Scenario::Failed => (
                "Documents couldn't load",
                "Your connection was interrupted. Retry to load the collection.",
                "Retry",
                "Project brief",
            ),
        };
        let resolve = state.clone();
        let light = t.readable_muted(0.9);
        let selected = match scenario {
            Scenario::Empty => 0,
            Scenario::NoResults => 1,
            Scenario::Failed => 2,
        };
        let choices = [Scenario::Empty, Scenario::NoResults, Scenario::Failed];
        let select = state.clone();
        pink::section_card(&t)
            .w_full()
            .max_w(px(500.0))
            .child(div().p(px(12.0)).child(pink::segmented(
                "empty-scenario",
                vec![
                    pink::Segment::new("empty", "Empty"),
                    pink::Segment::new("no-results", "No results"),
                    pink::Segment::new("error", "Error"),
                ],
                selected,
                248.0,
                pink::ControlSize::Md,
                &t,
                move |i, _, cx| {
                    select.update(cx, |d, cx| {
                        d.scenario = choices[*i];
                        d.resolved = false;
                        cx.notify();
                    });
                },
            )))
            .child(
                div()
                    .w_full()
                    .min_h(px(240.0))
                    .border_t_1()
                    .border_color(t.border)
                    .when(!resolved, |el| {
                        el.child(
                            pane().child(
                                column()
                                    .child(
                                        tile(&TileStyle {
                                            edge: t.border,
                                            fill: t.surface_raised.opacity(0.5),
                                        })
                                        .child(
                                            svg()
                                                .path(ICON_FOLDER)
                                                .size(ui_rems(TILE_GLYPH))
                                                .text_color(t.readable_icon(light)),
                                        ),
                                    )
                                    .child(title(t.text).child(heading))
                                    .child(description(light).child(copy))
                                    .child(
                                        Button::new("empty-resolve").label(action_label).on_click(
                                            move |_, _, cx| {
                                                resolve.update(cx, |d, cx| {
                                                    d.resolved = true;
                                                    cx.notify();
                                                });
                                            },
                                        ),
                                    ),
                            ),
                        )
                    })
                    .when(resolved, |el| {
                        el.child(
                            div().p(px(16.0)).child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_color(t.text)
                                    .child(
                                        svg()
                                            .path(ICON_FILE)
                                            .size(px(16.0))
                                            .text_color(t.readable_icon(light)),
                                    )
                                    .child(result),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .id("empty-preview-status")
                    .role(Role::Status)
                    .p(px(12.0))
                    .border_t_1()
                    .border_color(t.border)
                    .text_size(px(12.0))
                    .text_color(light)
                    .child(if resolved {
                        "Collection updated (preview)."
                    } else {
                        "Choose a scenario, then try the action."
                    }),
            )
    })
}
