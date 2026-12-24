# Pink UI design system

Pink UI is an independent Rust component library for GPUI applications.
Its purpose is to help developers build interfaces that are coherent,
understandable and responsive without making different products look identical.

The library is its own source of truth. Earlier application-specific
implementations are useful historical examples, not required specifications.
We can redesign or retire them.

## The visual language

- **Hierarchy before ornament.** One dominant action or reading priority per
  surface. Neutral canvas, content and chrome establish structure. Accent
  indicates focus, selection or the important next action, not decoration.
- **A shared foundation.** Use semantic color roles, text roles, spacing,
  corner radii, hit areas and motion presets. Components do not invent their
  own mini design systems. Allow deliberate customization through a resolved
  theme rather than private palettes.
- **Restraint with depth.** In-flow content stays flat; floating UI gets
  separation. Related surfaces use concentric corners when evenly inset.
  Start with hairlines and lightness differences rather than heavy shadows.
- **Typography with purpose.** Geist and Geist Mono are the baseline, not a
  hard dependency on any particular app. Use stable type roles: chrome,
  body, metadata, prose and code. Tabular numbers for changing metrics,
  consistent icon weight, stable tab widths and useful truncation. Keep
  meaningful filename suffixes visible and expose the complete filename.
- **Interaction explains itself.** Real controls have a visible purpose,
  meaningful labels, focus feedback, keyboard support and consistent state.
  Do not add a decorative status dot or duplicate a label merely to make a
  card feel richer. Long content, error, empty and busy states are first-class.
- **Motion carries meaning.** Feedback is quick and interruptible. A fold
  reveals content, a status transition explains a change, an indeterminate
  loader does not invent progress. Avoid continuous motion that adds nothing;
  respect reduced-motion settings.
- **Accessible in both themes.** Target at least 4.5:1 normal-text contrast
  and 3:1 meaningful control boundaries/state cues; do not rely on hue alone.
  Check the actual composite background, not token values in isolation.

## The component collections

The registry classifies all examples in three collections. These are roles,
not certification, release guarantees or a promise that every example has
already been reviewed.

| Collection | Purpose | Review standard |
| --- | --- | --- |
| Core | A single reusable building block, such as a button, menu surface, tab, switch or file badge | Unambiguous contract, states, sizing, theme, keyboard and accessibility where the component owns interaction |
| Patterns | A reusable composition that solves a recognizable task, such as a data table or date range flow | Realistic content, clear primary action, sensible recovery, fits different applications |
| Labs | Specialized ideas and historical app recipes | Demonstration quality only; rewrite, generalize or retire after evidence-based review |

Core is the first place to look. Patterns are examples to adapt to the host.
Labs preserve useful experiments without treating a product-specific sidebar
or mock workflow as a universal primitive. Existing slugs remain available
during the transition.

## Foundation API

Use `pink_ui::design` and `design::Tokens::get(cx)` for new code.
The original `pink_ui::pink` path still aliases the same implementation.
Theme, motion and primitives remain shared; no application repository or
runtime is required.

The [existing token reference](pink-design.md) documents the current
implementation, including earlier calibration choices. It is a baseline,
not a requirement to reproduce an obsolete application.

## Review workflow

1. State the user task and the primitive/pattern boundary. If the component
   has no purpose independent of a particular application, keep it in Labs
   until it has a reusable contract or retire it with a migration note.
2. Review the actual rendered UI in light and dark at interface sizes 12,
   16 and 20, plus constrained width and representative long content.
3. Check selection, focus, keyboard, pointer, busy, empty, error and recovery
   where relevant. Test system reduced motion. Host-adapted draw-only
   packages must document which behaviors the consumer supplies.
4. Compare against neighboring controls. Prefer an appropriate shared token
   or primitive over a special color, size or animation.
5. Run tests and the native/browser build paths. Keep source, examples and
   thumbnails aligned; do not claim accessibility or production readiness
   from a rendered screenshot alone.

## Transition

- Establish the independent foundation and catalog first.
- Refine Core by role: actions, inputs, menus and overlays, navigation,
  feedback, filenames and data presentation.
- Review Patterns against actual use cases; consolidate duplicated shell
  pieces and interaction patterns.
- Revisit Labs individually. Extract good primitives and scenarios,
  generalize or remove obsolete recipes, and document breaking changes.
- Only mark components as reviewed after their visual and behavioral checks.
