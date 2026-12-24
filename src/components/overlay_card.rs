//! Overlay Card: the `pink-overlay-card` package (`components/overlay-card`),
//! PINK's overlay cards as a single-GPUI package the app pins (UI rethink
//! decision 54). The gallery compiles the package's own source here,
//! unchanged, against its GPUI; PINK compiles the same file against its
//! patched one. The kit's `pink::tooltip_card`, `pink::TextTooltip`,
//! `pink::dialog_card` and `pink::stack_popup_card` draw with it through
//! [`tooltip_style`], [`dialog_style`] and [`stack_popup`]; this module adds
//! those and the story.

#[allow(dead_code)]
mod package {
    include!("../../components/overlay-card/src/lib.rs");
}
pub use package::*;

use gpui::{AnyView, App, FocusHandle, Window, div, prelude::*, px};

use crate::{
    motion,
    pink::{self, ButtonKind, ControlSize, Pink},
    story,
};

pub const NAME: &str = "Overlay Card";
pub const DESCRIPTION: &str = "Reusable tooltip, hover card and dialog surfaces, with appropriate elevation and compact or wrapping content.";

/// A tooltip card's colours on Pink's theme (PINK popover.rs
/// `tooltip_card`): `border_strong`, the opaque `tooltip_surface()`,
/// `tooltip_shadows()`, and Geist named on the card.
pub fn tooltip_style(t: &Pink) -> TooltipStyle {
    TooltipStyle {
        border: t.border_strong,
        background: t.tooltip_surface(),
        shadows: t.tooltip_shadows(),
        font_family: pink::SANS.into(),
    }
}

/// A dialog card's colours on Pink's theme (PINK popover.rs `dialog_card`):
/// the popover plate, a `separator(false)` edge and `text`. The kit's plate
/// is opaque, so the card lifts with the frost rings over `shadow_lg`
/// (chained by `pink::dialog_card`) rather than the package's plain one.
pub fn dialog_style(t: &Pink) -> DialogStyle {
    DialogStyle {
        border: t.separator(false),
        background: t.surface_bg(),
        text: t.text,
        lifted: false,
    }
}

/// A dialog's warning paint (PINK popover.rs `modal_warning`): the amber
/// wash and edge, and `warning_muted` floored on the wash over the dialog
/// plate and the modal scrim.
pub fn modal_warning(t: &Pink) -> ModalWarning {
    let wash = warning_wash(t.warning);
    ModalWarning {
        wash,
        border: warning_border(t.warning),
        text: t.readable_on_stacks(
            t.warning_muted,
            &[&[t.scrim(pink::MODAL_SCRIM), t.surface_bg(), wash]],
            pink::TEXT_CONTRAST_TARGET,
        ),
    }
}

struct Demo {
    open: bool,
    archived: bool,
    trigger: FocusHandle,
    cancel: FocusHandle,
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| {
        let t = Pink::get(cx);
        let state = window.use_keyed_state("overlay-demo", cx, |_, cx| Demo {
            open: false,
            archived: false,
            trigger: cx.focus_handle(),
            cancel: cx.focus_handle(),
        });
        let (open, archived, trigger, cancel) = {
            let d = state.read(cx);
            (d.open, d.archived, d.trigger.clone(), d.cancel.clone())
        };
        let opener = state.clone();
        let canceler = state.clone();
        let confirm = state.clone();
        let escape = state.clone();
        let warning = modal_warning(&t);
        pink::section_card(&t).w_full().max_w(px(520.0))
            .child(div().p(px(16.0)).flex().flex_col().gap(px(6.0))
                .child(div().text_color(t.text).child("Confirmation dialog"))
                .child(div().text_size(px(12.0)).text_color(t.readable_muted(0.9)).child("Try a reversible action with an explicit confirmation. Hover the action to see its tooltip.")))
            .child(div().relative().h(px(260.0)).flex().items_center().justify_center()
                .when(!open, |el| el.child(div().flex().items_center().gap(px(12.0))
                    .child(div().text_color(t.text).child(if archived { "Collection archived" } else { "Research collection" }))
                    .child(pink::button("overlay-card-open", ButtonKind::Secondary, ControlSize::Lg, &t)
                        .track_focus(&trigger).tooltip(pink::text_tooltip(if archived { "Return to active collections" } else { "Move to the archive" }))
                        .child(if archived { "Restore" } else { "Archive…" })
                        .on_click(move |_, window, cx| opener.update(cx, |d, cx| {
                            if d.archived { d.archived = false; } else {
                                d.open = true;
                                let target = d.cancel.clone();
                                window.on_next_frame(move |window, cx| window.focus(&target, cx));
                            }
                            cx.notify();
                        })))))
                .when(open, |el| el.child(pink::modal_scrim(&t).child(
                    motion::dialog_in("overlay-card-dialog", div().child(pink::dialog_card(&t)
                        .id("overlay-archive-dialog").role(gpui::Role::Dialog).aria_label("Archive collection")
                        .on_key_down(move |event, window, cx| {
                            if event.keystroke.key == "escape" {
                                escape.update(cx, |d, cx| {
                                    d.open = false;
                                    let target = d.trigger.clone();
                                    window.on_next_frame(move |window, cx| window.focus(&target, cx));
                                    cx.notify();
                                });
                                cx.stop_propagation();
                            }
                        })
                        .child(pink::dialog_title("Archive this collection?", &t))
                        .child(div().mt(px(6.0)).child(pink::dialog_body("The collection will disappear from the active list. You can restore it at any time.", &t)))
                        .child(warning_notice(&warning).mt(px(12.0)).p(px(8.0)).rounded(px(8.0)).text_size(px(12.0)).child("Only the collection is archived; documents remain intact."))
                        .child(div().mt(px(16.0)).flex().items_center().justify_end().gap(px(8.0))
                            .child(pink::button("overlay-card-cancel", ButtonKind::Ghost, ControlSize::Lg, &t)
                                .track_focus(&cancel).child("Cancel").on_click(move |_, window, cx| canceler.update(cx, |d,cx| {
                                    d.open = false; let target = d.trigger.clone(); window.on_next_frame(move |window,cx| window.focus(&target,cx)); cx.notify();
                                })))
                            .child(pink::button("overlay-card-archive", ButtonKind::Primary, ControlSize::Lg, &t)
                                .child("Archive").on_click(move |_, window, cx| confirm.update(cx, |d,cx| {
                                    d.open = false; d.archived = true; let target = d.trigger.clone(); window.on_next_frame(move |window,cx| window.focus(&target,cx)); cx.notify();
                                }))))))))))
    })
}
