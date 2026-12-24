# File badge

`pink-file-badge` is a host-adapted file label for GPUI interfaces. It
provides a compact badge for headers and a scaled file link for prose.
The package depends on crates.io `gpui = "=0.2.2"` in its own workspace.
The Pink UI gallery compiles the same `src/lib.rs` in place. Applications
may patch the GPUI dependency to their runtime to keep one type graph;
no other application repository is required.

## What it draws

- `badge(&BadgeStyle)`: the `HEIGHT` chip, `RADIUS` corners, its well and
  name `GAP` apart between `PAD_LEFT` and `PAD_RIGHT`, clipped, shrinking
  with its header.
- `well(background, artwork)`: the `WELL` counter-shaded seat, `WELL_RADIUS`
  corners, centring the host's file-type artwork (sized `GLYPH`).
- `name(text)`: the file's name on one line; the stem truncates before a recognizable extension. Hosts expose the full filename via tooltip and accessible name.
- `scaled_well(background, artwork)` and `file_link(well, text)`: the same
  well in Interface-scaled units (`ui_rems(WELL)`, artwork
  `ui_rems(GLYPH)`, fixed `WELL_RADIUS` corners) beside a Markdown
  paragraph that is one workspace file, `LINK_GAP` before the text, which
  takes the rest of the width.

The badge's sizes are fixed so it fills the tool header's detail slot at
every Interface size; the Markdown file link grows with its text. The host adds the rest: the resolved colours (the chip's
fill blended over its hover fade when it opens the file), the artwork and
name, the id, hover listener, role and accessible name, tooltip, frosted
backdrop and the open action.

## Use in an application

In the host's `Cargo.toml`:

```toml
pink-file-badge = { git = "https://github.com/novnski/pink-ui", rev = "<merged main commit>", package = "pink-file-badge" }
```

## Checks

- Alone: `cargo clippy --features gpui/runtime_shaders -- -D warnings` in this
  directory.
- In the gallery: `tests/file_badge.rs` lays a short and a truncated badge
  and a Markdown file link out at Interface sizes 12, 16 and 20.
