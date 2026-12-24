# Component review

This is a working review of the independently maintained library, not an accessibility
certification. The collection labels are product decisions: Core building blocks,
Patterns that solve a reusable task, and Labs experiments. All remain addressable during
the transition. A former app's layout is not a design requirement.

## Review coverage

The catalog's 115 entries were compared using the light and dark rendered
thumbnails. This identifies layout, hierarchy and thematic inconsistencies, but
does not verify every state or interaction. The native render smoke test mounts
every story at 12, 16 and 20 interface sizes, both themes, and with motion on and
off. Host-adapted packages are drawing APIs: the host supplies semantics and
actions. Keep their existing public signatures while improving the examples.

## Core

| Component | Decision |
| --- | --- |
| Attachment Thumb | Keep the primitive. Use actual file/preview/progress context rather than blank placeholder squares. |
| Button | Reworked to demonstrate action hierarchy, busy, disabled, confirmation and undo. |
| Code Block | Retain code, language and copy; shorten the gallery stack to prioritize a representative block. |
| Combobox | Retain compact search, selection and keyboard affordances. Test empty and long labels. |
| Date Range Picker | Retain actual range selection; check narrow width and selected range contrast. |
| Dropzone | Retain queued upload states and recovery; distinguish accepted file from upload completion. |
| Empty State | Reworked into three generic states with working actions rather than a tall collage of old-app panes. |
| File Badge | Preserve meaningful filename suffix and expose full filename. |
| Filter Menu | Keep structured filtering; check empty/reset/keyboard paths. |
| Find Bar | Keep search matches and next/previous affordances; test zero matches. |
| Icon Button | Reworked into a working navigation toolbar with labels, tooltips, disabled boundaries and content feedback. |
| Image Lightbox | Retain real preview, close and zoom. Check keyboard and small stage. |
| List Row | Retain stable row geometry, align metadata and separate actionable controls. |
| Loaders | Retain named progress roles. Avoid gratuitous perpetual animation and distinguish indeterminate from determinate. |
| Markdown List | Retain semantic reading structure and indent levels; verify nested long content. |
| Menu Card | Reworked into a sort picker with real selection, keyboard focus and dismissal. |
| Notice | Reworked to use actual composited-tone contrast and dismiss/retry/copy actions. |
| OTP Input | Retain paste and keyboard support; check invalid/code-expired/retry feedback. |
| Overlay Card | Reworked into a reversible archive confirmation with focus return and Escape dismissal. |
| Scroll Rail | Keep scroll overflow cue; check long content and focused keyboard use. |
| Section Header | Reworked into expandable content groups; disclosure chevrons and counts have meaning. |
| Segmented Control | Retain consistent selection across sizes and roles. |
| Settings Parts | Retain useful fields and shared row patterns, not an entire obsolete settings page. |
| Skeleton | Retain loading placeholders with content-shaped widths; avoid presenting as decorative progress. |
| Surface Toolbar | Retain search, breadcrumb and trailing action geometry; keep controls context-specific. |
| Switch | Reworked into labeled preferences with actual state updates and disabled example. |
| Tab Chip | Reworked into generic document tabs with selection, stable width, close and restore. |
| Toaster | Retain transient confirmations and undo; distinguish status from actions. |
| Trigger Chip | Reworked to show real export choices rather than model or permission labels. |

## Patterns

Preserve the shared tokens and the reusable workflow. The following are visual
first-pass decisions, not claims of full interaction testing:

- Data display: billing schedule, breakdown chart, compact breakdown, data table,
  experiment card, KPI chart, usage meter. Use a single reading hierarchy, real
  units and legends; long charts should not be clipped in the preview.
- Content: cited answer, comment card/thread, markdown message, message actions,
  reaction bar, user bubble, writing assistant, email draft. Prioritize content
  over chrome, use muted secondary metadata and genuine actions.
- Developer workflows: change summary, commit history/row, diff header/rows/viewer,
  file row/tree, terminal. Keep text legible, meaningful suffixes and real
  state; the host owns backend work.
- Navigation: command menu/row, profile menu, sidebar, tab bar, project card/row.
  Keep shared menu geometry, stable selection and visible focus; adapt data
  rather than invent a former product requirement.
- Setup and configuration: integration picker/settings, prompt library,
  progress tracker, settings section, setup guide, smart recommendation,
  stepper form, tips panel, notification stack. Keep clear routes to recovery;
  notifications and notice designs share semantic tones.
- Agent inbox and plan: useful for the agent workflow category without exposing
  internal product terminology as a required design contract.

## Labs

The 42 Labs are retained as experiments, not promoted as general-purpose
controls. Agent orchestration, chat/composer, model/permission workflows, old
full settings/welcome screens, branded tabs, status variants and diagnostic
surfaces can contribute generic primitives to Core. They should not dictate
the shared system. Rework or retire individual recipes only after checking
usefulness, actual behavior and migration impact.

## Remaining work

The entire catalog has a visual first pass and common render checks; the
remaining Core interactions and Patterns/Labs require focused verification
before any claim of production readiness. Do not conflate thumbnails,
panics-free rendering, and a complete accessibility/keyboard audit.

## Verification for this revision

- Native suite: 375 passing tests. The story matrix mounts all 115 stories
  under 12 combinations of theme, interface size and reduced motion.
- The optimized WebAssembly build and required disallowed-API Clippy check
  pass. The independently packaged file badge also passes its stricter
  standalone Clippy command against crates.io GPUI 0.2.2.
- Catalog checked at 320, 390, 768 and 1440 pixels in both themes.
  Thumbnail capture now fits tall content instead of forcing a cropped stage.
- Live demo checks in both themes: empty-state creation/retry, icon toolbar
  navigation, switch toggling and disabled state, section disclosure, tab
  selection and close, trigger/menu choice, notice retry, archive dialog
  Escape, confirmation and restore. Demo operations affect only preview
  state. These checks are not an external-host VoiceOver audit.
