//! Notice: the `pink-notice` package (`components/notice`), PINK's
//! in-context notice as a single-GPUI package the app pins (UI rethink
//! decision 54). The gallery compiles the package's own source here,
//! unchanged, against its GPUI; PINK compiles the same file against its
//! patched one. The Chat Composer's notice and the kit's `notice_action`
//! draw with it; this module adds only the story.

#[allow(dead_code)]
mod package {
    include!("../../components/notice/src/lib.rs");
}
pub use package::*;

use gpui::{
    AnyView, App, ClipboardItem, Hsla, IntoElement, Role, SharedString, Window, div, prelude::*,
    px, svg,
};

use crate::{
    HoverFill,
    pink::{self, Pink},
    story,
};

pub const NAME: &str = "Notice";
pub const DESCRIPTION: &str = "An in-context warning or error with a title, readable explanation and responsive recovery actions.";

const ICON_DANGER: &str = "icons/chat-composer/danger-triangle.svg";
const ICON_COPY: &str = "icons/chat-composer/copy.svg";

/// One notice as PINK's composer draws it (notice.rs `notice_chip`).
#[allow(clippy::too_many_arguments)]
fn notice(
    key: &'static str,
    warning: bool,
    title_text: &'static str,
    message_text: &'static str,
    action_label: &'static str,
    on_action: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    t: &Pink,
) -> impl IntoElement {
    let (accent, muted) = if warning {
        (t.warning, t.warning_muted)
    } else {
        (t.danger, t.danger_muted)
    };
    let background = pink::flatten(accent.opacity(0.08), t.canvas());
    let ink: Hsla = t.readable_on_stacks(muted, &[&[background]], pink::TEXT_CONTRAST_TARGET);
    let ring = t.focus_ring();
    let copy_key = format!("{key}-copy");
    plate(&NoticeStyle {
        plate: background,
        edge: accent.opacity(0.22),
        ink,
    })
    .child(
        title_row()
            .child(
                svg()
                    .path(ICON_DANGER)
                    .size(ui_rems(GLYPH))
                    .flex_none()
                    .text_color(ink),
            )
            .child(title(title_text))
            .child(spacer())
            .child(
                pink::notice_action(format!("{key}-action"), t)
                    .aria_label(action_label)
                    .on_click(on_action)
                    .child(action_label),
            )
            .child(
                copy_button()
                    .id(SharedString::from(copy_key.clone()))
                    .role(Role::Button)
                    .aria_label("Copy message")
                    .tab_index(0)
                    .focus_visible(move |style| pink::focus_ring(style, ring))
                    .on_key_down(pink::swallow_activation_key)
                    .tooltip(pink::text_tooltip("Copy message"))
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(format!(
                            "{title_text}: {message_text}"
                        )))
                    })
                    .hover_fill(copy_key, accent.opacity(0.0), accent.opacity(0.12))
                    .child(
                        svg()
                            .path(ICON_COPY)
                            .size(ui_rems(COPY_GLYPH))
                            .text_color(t.readable_tone(muted, 0.8)),
                    ),
            ),
    )
    .child(
        message(message_text)
            .id(SharedString::from(format!("{key}-message")))
            .role(Role::Alert)
            .aria_label(SharedString::from(format!("{title_text}: {message_text}"))),
    )
}

#[derive(Default)]
struct Demo {
    dismissed: [bool; 3],
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("notice-demo", cx, |_, _| Demo::default());
        let dismissed = state.read(cx).dismissed;
        let change = |i: usize| {
            let state = state.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |d, cx| {
                    d.dismissed[i] = true;
                    cx.notify();
                })
            }
        };
        let reset = state.clone();
        div()
            .w_full()
            .max_w(px(560.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().text_size(px(15.0)).text_color(t.text).child("Inline feedback"))
            .child(div().text_size(px(12.0)).text_color(t.readable_muted(0.9)).child("Try dismissing or retrying the simulated notices. Copy saves the full error text."))
            .child(div().w_full().when(!dismissed[0], |el| el.child(notice(
                "story-notice-failed",
                false,
                "Upload failed",
                "The server did not accept the file. Check the format before trying again.",
                "Dismiss",
                change(0),
                &t,
            ))).when(dismissed[0], |el| el.child(div().text_color(t.readable_muted(0.9)).child("Upload notice dismissed."))))
            .child(div().w_full().when(!dismissed[1], |el| el.child(notice(
                "story-notice-draft",
                true,
                "Draft not saved",
                "A temporary connection error prevented the draft from syncing.",
                "Retry",
                change(1),
                &t,
            ))).when(dismissed[1], |el| el.child(div().text_color(t.text).child("Draft synced successfully (preview)."))))
            .child(div().w_full().max_w(px(280.0)).when(!dismissed[2], |el| el.child(notice(
                "story-notice-narrow",
                false,
                "Can't attach",
                "Choose a PNG or JPEG image instead of a PDF.",
                "Dismiss",
                change(2),
                &t,
            ))).when(dismissed[2], |el| el.child(div().text_color(t.readable_muted(0.9)).child("Attachment notice dismissed."))))
            .child(div().flex().justify_end().child(pink::button("notice-reset", pink::ButtonKind::Secondary, pink::ControlSize::Md, &t)
                .child("Reset examples")
                .on_click(move |_, _, cx| reset.update(cx, |d, cx| {
                    d.dismissed = [false; 3];
                    cx.notify();
                }))))
    })
}
