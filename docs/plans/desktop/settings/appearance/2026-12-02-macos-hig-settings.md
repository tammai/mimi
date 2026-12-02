# Settings window: macOS Human Interface Guidelines styling

## Decision

The Settings window follows the macOS System Settings conventions from Apple's
Human Interface Guidelines. The subtitle overlay and floating control panel are
out of scope and keep their existing neutral palette.

- **Color:** system-like neutral surfaces with label / secondary-label text
  tiers. Selection, switches, primary (default) buttons, links, slider fills and
  focus rings use `--settings-accent`. In WebKit on macOS it resolves to
  `-apple-system-control-accent`, so it follows the user's System Settings accent
  color. Windows and Linux WebViews fall back to the default macOS blue
  (`#007aff` light, `#0a84ff` dark). The focus ring is the accent color at
  roughly 55% opacity.
- **Type:** 13 px regular for body text, row labels, buttons and sidebar items;
  13 px bold for group headings; 11 px for secondary help and captions; 20 px
  bold for page titles.
- **Structure:** rows that belong together sit in one inset rounded group
  (`--settings-group`) with hairline separators. A section body whose direct
  children are `.settings-row` elements becomes a group automatically. Other
  layouts opt in with `.settings-group`. The session controls, subtitle controls
  and service editor modules are groups.
- **Controls:** 28 px push buttons and pop-up buttons on a raised control
  surface (`--settings-control-shadow`). Pop-up menus highlight the active row
  with the accent color (`--select-hover-text` carries its text color into the
  portaled menu). Segmented controls show a raised selected segment. Switches
  are 38 × 22 with an accent track and a white knob. Pressed controls darken
  instead of scaling. Destructive alert actions use system red.
- **Dialogs:** `SettingsConfirmation` is portaled outside `.settings-console`,
  so its `THEME_PROPERTIES` list must include every token its CSS reads
  (accent, focus ring, control shadow). Dialog buttons are text-only push
  buttons, as in macOS sheets and alerts.
- **Sidebar:** source-list rows with accent-colored icons; the selected row is
  filled with the accent color. Labels stay on one line and truncate with an
  ellipsis (full name in a tooltip) when a translation does not fit.

## Not adopted

- macOS 26 Liquid Glass (a transparent settings window with a native glass
  backdrop, floating sidebar, hidden title bar and capsule controls) was tried
  and removed at the user's request on 2026-12-02. The window stays opaque.

## Verification limits

Checked against the settings layout fixture in Chrome (light/dark; English,
German and Vietnamese; 520 px and 900 px widths) and in the signed UI-only dev
app on macOS 26.7 with the default (blue) accent. Following a non-blue system
accent color has not been visually verified.
