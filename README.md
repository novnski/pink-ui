<p align="center">
  <a href="https://novnski.github.io/pink-ui/"><img src="docs/images/banner.png" alt="pink-ui" width="760"></a>
</p>

<p align="center">
  <a href="https://novnski.github.io/pink-ui/"><img alt="showcase: live" src="https://img.shields.io/badge/showcase-live-db2777"></a>
  <a href="https://github.com/novnski/pink-ui/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/novnski/pink-ui/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://crates.io/crates/gpui-pre"><img alt="GPUI: gpui-pre 0.3.9" src="https://img.shields.io/badge/GPUI-gpui--pre%200.3.9-7c3aed"></a>
  <img alt="Rust: stable" src="https://img.shields.io/badge/rust-stable-b7410e">
  <br>
  <a href="#components"><img alt="components: 115" src="https://img.shields.io/badge/components-115-ec4899"></a>
  <a href="https://gpui.rs"><img alt="platforms: anywhere GPUI runs" src="https://img.shields.io/badge/platforms-anywhere%20GPUI%20runs-0f766e"></a>
  <a href="LICENSE"><img alt="license: MIT" src="https://img.shields.io/badge/license-MIT-2563eb"></a>
</p>

# Pink UI

**An independent design system and component library for GPUI.**

Compose Rust interfaces from shared tokens, small building blocks and
task-focused patterns. The live showcase runs the same Rust code through
WebAssembly; it is not an HTML imitation.

[Live library](https://novnski.github.io/pink-ui/) ·
[Quick start](#using-it-in-an-app) ·
[Design principles](docs/design-system.md) ·
[Component review](docs/component-review.md) ·
[Contributing](CONTRIBUTING.md)

## Components

The registry contains three collections:

- **Core** — single-purpose building blocks and shared interaction primitives.
- **Patterns** — reusable compositions that solve recognizable tasks.
- **Labs** — specialized and historical examples, including experimental workflows.

Open the live library to browse the current catalog, search by component
or filter by collection and category. Each component has source and a
running demo. Collection membership is not an accessibility certification
or stability guarantee.

The library stands on its own; there is no dependency on an application
repository. Existing component imports and package names remain available
during the transition. New work uses the foundation in
[`pink_ui::design`](src/lib.rs) and the shared light/dark theme.

## Running the gallery

```sh
cargo run                                    # every component
cargo run -- reaction-bar --theme dark       # open one component
cargo run -- --list
```

The header switches light/dark; Ctrl+↑/↓ steps through the components and Ctrl+R replays the current demo.
Dark mode:

![The live Pink UI showcase in dark mode](docs/images/gallery-dark.jpg)

## Using it in an app

```toml
[dependencies]
pink-ui = { git = "https://github.com/novnski/pink-ui" }
gpui = { package = "gpui-pre", version = "=0.3.9" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.9", features = ["x11", "wayland"] }
```

```rust
use gpui::{App, Context, Window, WindowOptions, div, prelude::*};

struct Root;

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        pink_ui::motion::frame(window, cx); // advances hover fades and glides
        div()
            .size_full()
            .child(/* components */)
            .child(pink_ui::motion::driver()) // keeps frames coming while they move
    }
}

fn main() {
    gpui_platform::application().with_assets(pink_ui::Assets).run(|cx: &mut App| {
        pink_ui::init(cx); // theme, bundled fonts, text input keys
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Root)).unwrap();
    });
}
```

- **Theme**: `Theme::set_mode(ThemeMode::Dark, cx)` switches every component
  between the library's light and dark tokens.
- **Motion** ([`src/motion.rs`](src/motion.rs)): CSS `cubic-bezier` curves,
  transition specs, entrance helpers and eased hover fades. Hovers ease through
  the [`HoverFill`](src/interaction.rs) trait (`.hover_fill(..)`,
  `.hover_fill_fg(..)`), like CSS transitions.
- **Text input** ([`src/primitives/text_input.rs`](src/primitives/text_input.rs)):
  single- and multi-line fields with IME, selection, clipboard and word movement.
- **Design foundation** ([`src/pink.rs`](src/pink.rs), [`src/pink/`](src/pink)): the
  semantic tokens (`design::Tokens::get(cx)`) and color math, radius/spacing/type ladders,
  elevations, controls (`button`, `chip`, `segmented`, `toggle_switch`,
  `checkbox`, `status_pill`…), surfaces (`popover_card`, `menu_row`,
  `section_card`, `tooltip_card`, `dialog_card`…) and loaders
  (`breathing_orb`, `mini_glyph_spinner`, `shimmer_text`…) – what every
  component is built from.
- **Fonts**: Geist and Geist Mono (the components), Inter (gallery and site
  chrome) and JetBrains Mono are bundled and registered by `init`.

### In an app with its own GPUI

The `pink-ui` crate brings its own GPUI (`gpui-pre`). An app that already has
a GPUI runtime can depend on the packages under
[`components/`](components) instead. Each is its own workspace and depends
only on crates.io `gpui = "=0.2.2"`, which the app patches to its runtime, so
one GPUI type graph remains. Pin a merge commit on `main`:

```toml
[dependencies]
pink-menu-card = { git = "https://github.com/novnski/pink-ui", rev = "<merge commit on main>", package = "pink-menu-card" }

[patch.crates-io]
gpui = { path = "path/to/your/gpui" }
```

A package draws; the app passes resolved colours, fonts and text and adds the
ids, accessibility, focus, tooltips and listeners. Use a pinned revision and update your adapter when the package API changes.

## In the browser

There is no HTML version of the components to keep in sync: the showcase runs
the same Rust code. GPUI's web platform (`gpui_web`, published as
`gpui-pre-web`) draws into a `<canvas>` with WebGPU, falling back to WebGL2, so
the library compiles to `wasm32-unknown-unknown` unchanged.

- [`web/`](web) is a small wasm-bindgen crate that opens one GPUI window on
  the page and exposes `start`, `show`, `set_theme` and `replay` to
  JavaScript, plus `catalog()`, the component list as JSON, which the site's
  build reads from Node.
- [`site/`](site) is the static showcase: plain HTML, CSS and JS. Each
  component page embeds `play.html`, which hosts the wasm module; switching
  components calls `show` instead of reloading it.
- [`scripts/build-site.sh`](scripts/build-site.sh) builds both into
  `site/dist/`, and [`.github/workflows/pages.yml`](.github/workflows/pages.yml)
  deploys that to GitHub Pages on every push to `main`. The catalog's
  thumbnails are committed in `site/thumbs/`; after changing how a component
  looks, rerender them with `node scripts/site/thumbnails.mjs site/dist`
  (needs Playwright), which also fails if any component panics in the
  browser.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129   # must match Cargo.lock
scripts/build-site.sh
python3 -m http.server -d site/dist 8000         # http://localhost:8000
```

Browser builds are single-threaded (threads would need nightly Rust and
cross-origin isolation headers, which GitHub Pages can't send), and clocks
come from `web_time`, since `std::time::Instant` panics on wasm32. Clippy
enforces the latter for the wasm target (see `clippy.toml`).

## Development

GPUI on Linux needs the X11/Wayland and Vulkan development packages:

```sh
sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev \
  libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev
```

The library tracks [`gpui-pre`](https://crates.io/crates/gpui-pre), weekly
snapshots of Zed's GPUI (the crates.io `gpui` release predates the web
platform). Versions are pinned exactly; bump `gpui-pre` and `gpui-pre-platform`
together, in both `Cargo.toml` and `web/Cargo.toml`.

`scripts/screenshot.sh <slug> [light|dark] [out.png] [WxH]`
renders a component headlessly (Xvfb, openbox, xdotool, ImageMagick). See
[CONTRIBUTING.md](CONTRIBUTING.md) for how a component is built.

## License

[MIT](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for GPUI,
the Pink app's UI crate and icon sets, the bundled fonts and the MIT-licensed
work some components were first ported from.
