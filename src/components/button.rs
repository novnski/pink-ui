//! Button: one shared action control in three sizes and four semantic variants.
//! Primary is the main action in a group; secondary and ghost actions support
//! it; destructive actions use the danger role. Loading blocks repeated
//! activation, and keyboard focus is always visible.
//!
//! ```ignore
//! Button::new("save").label("Save changes").on_click(|_, _, _| {});
//! Button::new("check")
//!     .secondary()
//!     .icon(button::icon("refresh"))
//!     .label(if checking { "Checking…" } else { "Check for updates" })
//!     .loading(checking);
//! ```

// The control frame is the `pink-button` package (`components/button`),
// the kit's frame as a single-GPUI package PINK pins (UI rethink decision
// 54). The gallery compiles the package's own source here, unchanged,
// against its GPUI; the kit (`pink::button`, `icon_button`, `select`,
// `chip`) draws through it.
#[allow(dead_code)]
mod package {
    include!("../../components/button/src/lib.rs");
}
pub use package::*;

use std::{collections::HashMap, rc::Rc, time::Duration};

use gpui::{
    AnyView, App, ClickEvent, Context, Div, ElementId, Hsla, IntoElement, SharedString, Task,
    Window, div, prelude::*, px,
};

use crate::{
    motion,
    pink::{self, ButtonKind, Pink, layout, loaders},
    story,
};

pub const NAME: &str = "Button";
pub const DESCRIPTION: &str = "Primary, secondary, ghost and danger push buttons in three sizes, with glyphs, icon-only squares and a busy spinner";

/// The demo's glyphs, copied from Pink's Solar Linear set: `refresh`, `copy`,
/// `copy-check`, `more-horizontal` and `arrow-right-up`.
pub fn icon(name: &str) -> SharedString {
    format!("icons/button/{name}.svg").into()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// The one solid action in a group: a `text`-colored plate (easing to 86%
    /// on hover) with an `on_solid` label (Pink `ButtonKind::Primary`).
    #[default]
    Primary,
    /// A faint filled plate with a `separator(true)` edge and a `text` label
    /// (Pink `ButtonKind::Secondary`).
    Secondary,
    /// A quiet action on a faint resting plate; the muted label brightens to
    /// `text` on hover (Pink `ButtonKind::Ghost`). Icon-only, it is Pink's
    /// transparent `icon_button`.
    Ghost,
    /// The solid red plate for deleting (Pink `ButtonKind::Danger`).
    Destructive,
}

impl ButtonVariant {
    fn kind(self) -> ButtonKind {
        match self {
            ButtonVariant::Primary => ButtonKind::Primary,
            ButtonVariant::Secondary => ButtonKind::Secondary,
            ButtonVariant::Ghost => ButtonKind::Ghost,
            ButtonVariant::Destructive => ButtonKind::Danger,
        }
    }

    /// The glyph tone (Pink `button::glyph`): the shared `readable_muted(0.95)`
    /// on the faint plates, the label color on the solid ones. It doesn't
    /// follow the hover; only the icon button's glyph does.
    fn glyph_tone(self, t: &Pink) -> Hsla {
        match self {
            ButtonVariant::Primary => t.on_solid,
            ButtonVariant::Destructive => t.on_danger(),
            ButtonVariant::Secondary | ButtonVariant::Ghost => t.glyph_tone(),
        }
    }

    /// The spinner's row tints: the accent glyph palette on the faint plates
    /// (Pink `gradient_spinner`), a single label-colored tint on the solid
    /// plates, where violet would sink into the fill.
    fn spinner_tints(self, t: &Pink) -> [Hsla; 3] {
        match self {
            ButtonVariant::Primary => [t.on_solid; 3],
            ButtonVariant::Destructive => [t.on_danger(); 3],
            ButtonVariant::Secondary | ButtonVariant::Ghost => t.glyph,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    /// 24 high, 11/14 type, 12 px glyphs: toolbars and inline row actions.
    Sm,
    /// 28 high, 12/16 type, 14 px glyphs: the settings control column.
    #[default]
    Md,
    /// 32 high, 13/18 type, 16 px glyphs: dialogs.
    Lg,
}

impl ButtonSize {
    fn control(self) -> ControlSize {
        match self {
            ButtonSize::Sm => ControlSize::Sm,
            ButtonSize::Md => ControlSize::Md,
            ButtonSize::Lg => ControlSize::Lg,
        }
    }

    /// The spinner's cell: 2.5 in a 12–14 px glyph box (Pink
    /// `composer/goals.rs` `SPINNER_CELL`), 3 in the 16 px one (Pink's
    /// sign-in poll spinner).
    fn spinner_cell(self) -> f32 {
        match self {
            ButtonSize::Sm | ButtonSize::Md => 2.5,
            ButtonSize::Lg => 3.0,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<SharedString>,
    icon_right: Option<SharedString>,
    tooltip: Option<SharedString>,
    loading: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            icon: None,
            icon_right: None,
            tooltip: None,
            loading: false,
            disabled: false,
            on_click: None,
        }
    }

    /// The text; leave it out for an icon-only square button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An SVG under `assets/` before the label, sized for the button (see
    /// [`icon`] for the demo's set).
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// An SVG under `assets/` after the label, like Pink's "Go to chat ↗".
    pub fn icon_right(mut self, path: impl Into<SharedString>) -> Self {
        self.icon_right = Some(path.into());
        self
    }

    /// Pink's text tooltip after the shared 400 ms delay; it also names the
    /// button for assistive tech when there is no label. Icon-only buttons
    /// should always have one.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Swaps the leading glyph for Pink's gradient spinner and stops taking
    /// clicks, at full strength. Pair it with a busy label ("Checking…").
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Rests the button at 45% with no hover, pointer, tab stop or clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// Pink's gradient spinner centered in a glyph-sized box, so it takes the
/// glyph's place without moving the label (Pink: `composer/goals.rs`
/// `goal_control`, spinning).
fn busy_glyph(variant: ButtonVariant, size: ButtonSize, t: &Pink) -> Div {
    div()
        .flex_none()
        .size(px(size.control().glyph()))
        .flex()
        .items_center()
        .justify_center()
        .child(loaders::gradient_spinner(
            size.spinner_cell(),
            variant.spinner_tints(t),
        ))
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Pink::get(cx);
        let size = self.size.control();
        let id = SharedString::from(self.id.to_string());
        let square = self.label.is_none();
        let enabled = !self.disabled && !self.loading;
        let name = self.label.clone().or(self.tooltip.clone());

        let el = if square && self.variant == ButtonVariant::Ghost && !self.loading {
            // Pink: button.rs icon_button
            let glyph = self.icon.or(self.icon_right).unwrap_or_default();
            pink::icon_button_enabled(id, glyph, size, !self.disabled, &t)
        } else {
            // Pink: button.rs button / button_keyed
            let tone = self.variant.glyph_tone(&t);
            let leading = if self.loading {
                Some(busy_glyph(self.variant, self.size, &t).into_any_element())
            } else {
                self.icon
                    .map(|path| pink::glyph(path, size).text_color(tone).into_any_element())
            };
            // In a square the spinner stands in for whichever glyph it had.
            let trailing = self
                .icon_right
                .filter(|_| !(square && self.loading))
                .map(|path| pink::glyph(path, size).text_color(tone));
            pink::button_enabled(id, self.variant.kind(), size, enabled, &t)
                // The control that is working keeps full strength for its spinner.
                .when(self.loading && !self.disabled, |el| el.opacity(1.))
                .when(square, |el| el.w(px(size.height())).px(px(0.)))
                // A busy icon-only Ghost stays the transparent icon button.
                .when(square && self.variant == ButtonVariant::Ghost, |el| {
                    el.bg(gpui::transparent_black())
                })
                .children(leading)
                .children(self.label)
                .children(trailing)
        };

        motion::keep_alive(window);
        el.when_some(name, |el, name| el.aria_label(name))
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(pink::text_tooltip(tip))
                    .tooltip_show_delay(layout::TOOLTIP_DELAY)
            })
            .when_some(self.on_click.filter(|_| enabled), |el, handler| {
                el.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}

// ---------------------------------------------------------------------------
// Story: focused control variants and a simulated action workflow.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Save {
    #[default]
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Removal {
    #[default]
    Idle,
    Confirm,
    Removed,
}

#[derive(Default)]
struct Demo {
    save: Save,
    removal: Removal,
    details: bool,
    last: Option<&'static str>,
    tasks: HashMap<&'static str, Task<()>>,
}

impl Demo {
    fn start_save(&mut self, cx: &mut Context<Self>) {
        if self.save == Save::Saving {
            return;
        }
        self.save = Save::Saving;
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1200))
                .await;
            this.update(cx, |demo, cx| {
                demo.save = Save::Saved;
                cx.notify();
            })
            .ok();
        });
        self.tasks.insert("save", task);
        cx.notify();
    }
}

fn row(title: &'static str, description: &'static str, buttons: Vec<Button>, t: &Pink) -> Div {
    pink::card_row(false, t)
        .child(pink::row_text(title, Some(description.into()), t))
        .child(pink::row_controls().children(buttons))
}

fn showcase(window: &mut Window, cx: &mut App) -> Div {
    let t = Pink::get(cx);
    let demo = window.use_keyed_state("button-demo", cx, |_, _| Demo::default());
    let (save, removal, details, last) = {
        let d = demo.read(cx);
        (d.save, d.removal, d.details, d.last)
    };
    let act = |action: fn(&mut Demo, &mut Context<Demo>)| {
        let demo = demo.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| demo.update(cx, action)
    };
    let record = |label: &'static str| {
        let demo = demo.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            demo.update(cx, |d, cx| {
                d.last = Some(label);
                cx.notify();
            })
        }
    };
    let variants = pink::section_card(&t)
        .child(pink::section_header(
            "Button variants",
            Some("Choose the role of the action, not a different color for every button.".into()),
            &t,
        ))
        .child(row(
            "Primary",
            "The one main action.",
            vec![
                Button::new("variant-primary")
                    .label("Continue")
                    .on_click(record("Continue")),
            ],
            &t,
        ))
        .child(row(
            "Secondary and ghost",
            "Supporting actions.",
            vec![
                Button::new("variant-secondary")
                    .secondary()
                    .label("Preview")
                    .on_click(record("Preview")),
                Button::new("variant-ghost")
                    .ghost()
                    .label("Back")
                    .on_click(record("Back")),
            ],
            &t,
        ))
        .child(row(
            "Sizes",
            "Compact, default and larger hit areas.",
            vec![
                Button::new("size-sm")
                    .secondary()
                    .size(ButtonSize::Sm)
                    .label("Small")
                    .on_click(record("Small")),
                Button::new("size-md")
                    .secondary()
                    .size(ButtonSize::Md)
                    .label("Medium")
                    .on_click(record("Medium")),
                Button::new("size-lg")
                    .secondary()
                    .size(ButtonSize::Lg)
                    .label("Large")
                    .on_click(record("Large")),
            ],
            &t,
        ))
        .child(row(
            "Icon and disabled",
            "The icon has a label; the unavailable control stays disabled.",
            vec![
                Button::new("details")
                    .ghost()
                    .icon(icon("more-horizontal"))
                    .tooltip("Toggle details")
                    .on_click(act(|d, cx| {
                        d.details = !d.details;
                        cx.notify();
                    })),
                Button::new("unavailable")
                    .secondary()
                    .label("Unavailable")
                    .disabled(true),
            ],
            &t,
        ))
        .when(details || last.is_some(), |card| {
            card.child(
                div()
                    .px(px(pink::space::MD))
                    .py(px(pink::space::SM))
                    .text_size(px(pink::text::FOOTNOTE))
                    .text_color(t.readable_muted(0.85))
                    .child(if details {
                        "Icon action: details are open.".to_owned()
                    } else {
                        format!("Last action: {}", last.unwrap_or("None"))
                    }),
            )
        });

    let workflow = pink::section_card(&t)
        .child(pink::section_header(
            "Action states",
            Some("A local demonstration; no external data is changed.".into()),
            &t,
        ))
        .child(row(
            "Save preferences",
            match save {
                Save::Idle => "Ready to save.",
                Save::Saving => "Saving the example preferences.",
                Save::Saved => "Example preferences saved.",
            },
            vec![
                Button::new("save")
                    .label("Save changes")
                    .loading(save == Save::Saving)
                    .on_click(act(Demo::start_save)),
            ],
            &t,
        ))
        .child(row(
            "Remove a sample item",
            match removal {
                Removal::Idle => "Ask before removing.",
                Removal::Confirm => "Confirm removal of the sample item?",
                Removal::Removed => "Sample removed; you can undo.",
            },
            match removal {
                Removal::Idle => vec![
                    Button::new("remove-request")
                        .destructive()
                        .label("Remove")
                        .on_click(act(|d, cx| {
                            d.removal = Removal::Confirm;
                            cx.notify();
                        })),
                ],
                Removal::Confirm => vec![
                    Button::new("remove-cancel")
                        .secondary()
                        .label("Cancel")
                        .on_click(act(|d, cx| {
                            d.removal = Removal::Idle;
                            cx.notify();
                        })),
                    Button::new("remove-confirm")
                        .destructive()
                        .label("Confirm removal")
                        .on_click(act(|d, cx| {
                            d.removal = Removal::Removed;
                            cx.notify();
                        })),
                ],
                Removal::Removed => vec![
                    Button::new("remove-undo")
                        .secondary()
                        .label("Undo")
                        .on_click(act(|d, cx| {
                            d.removal = Removal::Idle;
                            cx.notify();
                        })),
                ],
            },
            &t,
        ));

    div()
        .w(px(560.))
        .max_w_full()
        .font_family(pink::SANS)
        .text_color(t.text)
        .flex()
        .flex_col()
        .gap(px(layout::SECTION_GAP))
        .child(variants)
        .child(workflow)
}

pub fn story(_window: &mut Window, cx: &mut App) -> AnyView {
    story::view(cx, |window, cx| showcase(window, cx))
}
