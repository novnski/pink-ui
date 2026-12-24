//! File Badge: a compact filename with a file-type icon, optional interaction
//! and suffix-preserving truncation. The standalone draw-only package supplies
//! its geometry; the host provides names, focus, tooltip and action. The
//! gallery demonstrates a real selection without opening external files.

#[allow(dead_code)]
mod package {
    include!("../../components/file-badge/src/lib.rs");
}
pub use package::*;

use std::{cell::Cell, rc::Rc};

use gpui::{AnyView, App, IntoElement, Role, SharedString, Window, div, img, prelude::*, px};

use crate::{
    motion,
    pink::{self, Pink},
    story,
};

pub const NAME: &str = "File Badge";
pub const DESCRIPTION: &str = "A compact filename badge with a file-type icon and an extension that remains visible when the stem truncates. Render it as a link or a non-interactive label.";

const FILE_RUST: &str = "icons/tool-call-card/file-rust.svg";
const FILE_RUST_DARK: &str = "icons/tool-call-card/file-rust-dark.svg";
const FILE_DOCUMENT: &str = "icons/tool-call-card/file-document.svg";
const FILE_DOCUMENT_DARK: &str = "icons/tool-call-card/file-document-dark.svg";

/// A badge for a file label or a preview action. The full name is always
/// available to assistive technology and on pointer hover.
fn file(
    key: &'static str,
    name_text: &'static str,
    rust: bool,
    opens: bool,
    selected: &Rc<Cell<Option<&'static str>>>,
    t: &Pink,
) -> impl IntoElement {
    let artwork = match (rust, t.dark) {
        (true, true) => FILE_RUST_DARK,
        (true, false) => FILE_RUST,
        (false, true) => FILE_DOCUMENT_DARK,
        (false, false) => FILE_DOCUMENT,
    };
    let seat = pink::grey(if t.dark { 0 } else { 255 }).opacity(0.16);
    let hover_key = SharedString::from(format!("{key}-fade"));
    let focus = t.focus_ring();
    let selected = selected.clone();
    badge(&BadgeStyle {
        background: if opens {
            motion::hover_blend(&hover_key, t.ink(0.06), t.ink(0.11))
        } else {
            t.ink(0.06)
        },
        text: t.readable_muted(0.95),
    })
    .id(key)
    .tooltip(pink::text_tooltip(name_text))
    .when(opens, |el| {
        el.role(Role::Button)
            .aria_label(format!("Preview {name_text}"))
            .tab_index(0)
            .focus_visible(move |style| pink::focus_ring(style, focus))
            .cursor_pointer()
            .on_hover(motion::hover_listener(hover_key))
            .on_click(move |_, window, _| {
                selected.set(Some(name_text));
                window.refresh();
            })
    })
    .when(!opens, |el| el.role(Role::Label).aria_label(name_text))
    .child(well(seat, img(artwork).flex_none().size(px(GLYPH))))
    .child(name(name_text))
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    let selected = Rc::new(Cell::new(None));
    story::view(cx, move |_, cx| {
        let t = Pink::get(cx);
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(pink::space::MD))
            .child(file(
                "story-file-badge-open",
                "file_badges.rs",
                true,
                true,
                &selected,
                &t,
            ))
            .child(file(
                "story-file-badge-label",
                "release-notes.md",
                false,
                false,
                &selected,
                &t,
            ))
            .child(div().w(px(120.0)).flex().child(file(
                "story-file-badge-narrow",
                "an-unusually-long-file-name.rs",
                true,
                true,
                &selected,
                &t,
            )))
            .child(div().w(px(120.0)).flex().child(file(
                "story-file-badge-archive",
                "workspace-snapshot.tar.gz",
                false,
                true,
                &selected,
                &t,
            )))
            .child(
                div()
                    .w(px(260.0))
                    .text_size(px(pink::text::CAPTION))
                    .text_color(t.readable_muted(0.85))
                    .child(
                        selected
                            .get()
                            .map(|name| format!("Preview: {name}"))
                            .unwrap_or_else(|| {
                                "Select a file badge to preview its full name.".to_string()
                            }),
                    ),
            )
    })
}
