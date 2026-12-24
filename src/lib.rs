//! pink-ui: animated components for [GPUI](https://gpui.rs).
//!
//! An independent, composable design system for GPUI, with shared semantic
//! tokens and live native and WebAssembly stories. Call [`init`] at startup.
//! [`components::COMPONENTS`] lists the library and its example recipes.
//! The [`design`] module is the public foundation; the historic `pink`
//! module stays available for existing consumers.
//!
//! ```no_run
//! use pink_ui::components::profile_menu::{ProfileMenu, ProfileSetup};
//! use gpui::{App, Context, Window, WindowOptions, div, prelude::*};
//!
//! struct Root;
//!
//! impl Render for Root {
//!     fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         pink_ui::motion::frame(window, cx); // eased hovers, once per frame
//!         div()
//!             .size_full()
//!             .child(
//!                 ProfileMenu::new("account", "Lena Hartmann", "lena@fastmail.com")
//!                     .setup(ProfileSetup::new(3, 5).next("Add a profile photo")),
//!             )
//!             .child(pink_ui::motion::driver())
//!     }
//! }
//!
//! gpui_platform::application().with_assets(pink_ui::Assets).run(|cx: &mut App| {
//!     pink_ui::init(cx);
//!     cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Root)).unwrap();
//! });
//! ```

pub mod assets;
pub mod components;
pub mod interaction;
pub mod motion;
pub mod pink;
pub mod primitives;
pub mod story;
pub mod theme;

/// Shared design tokens, roles, geometry and component recipes.
/// The implementation currently lives in the compatibility `pink` module;
/// both paths refer to the same types and functions.
pub mod design {
    pub use crate::pink::Pink as Tokens;
    pub use crate::pink::*;
}

pub use assets::Assets;
pub use interaction::HoverFill;
pub use theme::{ActiveTheme, Theme, ThemeMode};

/// Sets up the theme global, the bundled fonts and the text input key bindings.
pub fn init(cx: &mut gpui::App) {
    theme::Theme::init(cx);
    assets::load_fonts(cx);
    primitives::text_input::bind_keys(cx);
}
