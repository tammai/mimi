# UI consistency and feedback / 界面一致性与操作反馈

修改设置、系统托盘菜单或字幕浮窗前，先阅读此规范。修复重复的界面问题时，
必须排查其他页面的同类控件，同时检查成功、失败、弹窗和异步结果迟到的路径。

Read this before changing settings, the native tray menu or the subtitle overlay.
These project rules apply to implementation and review.

## Layout

- Start with the existing design tokens, components, icons and nearby screens.
  Settings follows the macOS Human Interface Guidelines: neutral system
  surfaces, inset grouped rows and the user's system accent color for selection,
  switches, primary actions and focus rings (`--settings-accent`, default macOS
  blue on Windows/Linux). Keep accent use to those roles; use other status
  colors only for a concrete state and preserve existing provider branding.
  The subtitle overlay and floating control panel keep their neutral palette.
- Configuration pickers show the provider mark in both the selected value and
  every option, including editable Quick setup presets, consistently with the
  floating controls. Application pickers
  share one icon slot; match fallback symbols to the artwork's visible size.
  Center the SVG's drawn bounds, not just its canvas; asymmetric marks can
  look off-center inside a correctly centered wrapper.
  macOS raster icons must cover at least twice their CSS dimensions for Retina
  displays, without increasing the bounded icon cache or fetching remote assets.
- Name the actual function, state or action in plain language. Do not use slogans,
  promises or personified service names such as “translation partner”. Preview
  captions use ordinary sample text. Describe only capabilities available on
  that platform; omit unsupported features from product copy.
- Service help explains the actual workflow and relevant choice boundaries;
  a brand, model name or acronym alone is not an explanation. Check copy against
  the implemented route. Keep custom-protocol details in confirmation/editor
  help, with a plain-language purpose in the initial service picker.
  Break multi-part help at semantic boundaries (workflow, then requirements or
  limits); preserve those breaks while allowing narrow-window wrapping.
- Make the title, current state, main action and detail areas easy to distinguish.
  Group related controls, use consistent button sizes and align actions right.
  Do not scatter buttons across large blank areas or add cards to every row.
  In configuration lists, keep actions in one compact strip; move the whole
  strip below the identity when needed instead of using a two-row action block
  that inflates short rows. Keep action wording at minimum width, omit redundant
  icons if necessary, and check artwork bounds as well as its outer icon slot.
  Keep configuration order stable when selection changes; mark the active row. Omit
  routine saved/ready credential state from lists and editor headers, including
  redundant help icons; show missing or unavailable state when the user needs
  to act. A provider mark does not need a repeated brand-name subtitle under a
  configuration alias. Retain distinct user-defined recognition names.
- Reading and playback surfaces should give space to the content. Separate
  finding a saved session from reading it; keep export in one entry and put
  occasional rename/delete actions under More. Playback should present one
  stable player, not replace a “Play” action with a second unstarted player.
  Check actual available text width before choosing bilingual columns.
- Navigation must define scroll and focus together. Enter settings subpages at
  the top after content replacement; return to a list at its saved position and
  entry control. Category switches start at the top without stealing sidebar
  focus. Keep modal cancellation and ordinary data refreshes in place. Test
  from a scrolled viewport, including lower-list entries and native deep links;
  a successful click alone does not establish navigation acceptance.
- On desktop, a single configuration opens directly into its settings, with Add in the
  header. Preserve unsaved drafts when adding is cancelled, restore the editor
  position and focus, and invalidate saved-secret reveals while it is hidden.
  Multiple configurations keep a list in saved order.
- With no configurations, show the service picker directly after a successful
  settings load. Let its heading and choices express the next step, without a
  repeated introductory sentence. Omit an intermediate empty page and
  cancel-to-empty action, and create only after confirmation.
  Reuse the same responsive picker for later Add actions; loading failures
  remain retryable errors rather than being presented as a fresh install.
- Keep essential labels, choices and actionable errors readable at normal text
  size. Put non-essential explanations behind hover/focus help icons. Long raw
  diagnostics and advanced details start collapsed; bound long lists and text.
- Omit explanations that merely repeat a label, button or familiar action;
  moving them into a tooltip does not make them useful. Help should add a
  non-obvious constraint, consequence or prerequisite. Do not repeat Mimi's
  branding inside a control when it identifies nothing new; use the operation's
  state and data to establish the visual hierarchy.
- Verify wrapping, narrow windows, long labels, empty content and light/dark
  themes. Interactive controls, including help and toast dismissal, keep pointer
  cursors; preserve disabled, text-input, slider and resize cursors.
- Distinguish temporary busy controls from unavailable choices. A pending
  preference or session change may block conflicting input without dimming an
  entire floating panel. Keep its geometry and visible selection stable; use
  accessible busy state and local progress where appropriate. Empty or
  unsupported choices retain their unavailable appearance and explanation.
- Live subtitle geometry needs a stable reading edge as well as unclipped text.
  Automatic glides must retain ownership across row measurement and streaming
  revisions; pointer clicks cannot turn their pending scroll events into history
  intent. Test chunk growth crossing the compact line budget with real browser
  geometry, and finish pointer interactions even when release occurs outside.
  Preserve status-light animation identities when pausing invisible tracks;
  system chrome rules must not override their explicit motion setting.
  Resize ownership ends on capture loss, unmount, disabling and primary-button
  loss as well as release. Clear it before releasing capture; duplicate native
  completion without an active gesture must not replace a newer presentation.
- Windows control-window measurements are CSS pixels, not native logical pixels.
  Report the WebView's `devicePixelRatio` with capsule width and panel height,
  and divide by the native window DPI scale before sizing against monitor bounds.
  WebView `ZoomFactor` alone does not include the observed Windows text scaling.
  Preserve accessibility scaling; size both fixed and measured dimensions in
  the same units. Re-measure on viewport/DPI changes even when content width is
  unchanged, and verify the actual native capsule and expanded panel.
- Reserve readable label space and bound picker columns. Put ongoing device
  feedback in `SettingsRow.feedback`, below the label/control grid; never put a
  long status sentence beside a picker inside the auto-sized control column.
  Stack application and output pickers at narrow widths together.
- Put related setting rows in one inset group (`.settings-group`, or a section
  body whose direct children are rows) separated by hairlines; do not add
  `settings-divider` elements inside a group. A no-overflow result alone is not
  visual acceptance: inspect the screenshot for touching control borders,
  vertical rhythm and heading/section separation before presenting it.
- Check all nine supported interface languages (Simplified/Traditional Chinese, English, Japanese, Korean,
  French, German, Thai and Russian) at the default and minimum window widths.
  Include Windows-only output choices and Linux-only recovery states even when
  developing on macOS. A hidden native capability must have an explicit local
  fixture; a successful macOS screen alone cannot cover that control. Reuse
  `scripts/frontend/fixtures/settings-layout.html` and `scripts/frontend/verify-settings-layout.js`
  for actual browser geometry, and keep the native-device evidence separate.
  In a fresh checkout, load the Vite root page once before opening fixtures
  that import optimized dependencies from `/node_modules/.vite/deps/`.
  Check the floating control panel at its native width of 280 CSS pixels and
  at 240 pixels under width pressure. Include a long selected language in
  each field. Measure the rendered text, menu bounds and button hit areas.
  Keep hover, animation and media checks in the foreground, with one browser
  controller at a time. Inspecting another page or native app can pause frames
  or playback; restore focus before retrying and record interrupted playback
  as incomplete acceptance.
  After a fixture scrolls, wait for actual rendering frames before opening a
  menu. A timer fallback does not drain pending scroll events: a late event
  can correctly dismiss the newly opened menu. Bound that wait and report a
  timeout as incomplete test infrastructure, preserving the original assertions.
  Media fixtures must match the app's StrictMode lifecycle. Ref cleanup must
  stop and release media on detach while restoring a valid source if React
  reattaches that same node during its development checks. A mocked `play()`
  resolving, or a loaded player after hot reload, does not establish first-play
  acceptance: test from an unloaded record in the signed native app.
  Memoized children that read localized copy must subscribe to the locale or
  receive it as a prop. Check paused/static content too; do not remount subtitle
  history to refresh labels and lose the reader's scroll position.
- Bound presentation work to its owner: closed pickers need no option rows,
  unrelated element scrolls need no tooltip measurements, and unchanged subtitle
  text needs no repeat formatting. Preserve keyboard intent when skipping an
  equal cursor index. Pause presentation polling on document visibility changes,
  not ordinary focus loss; keep explicit playback lifetime independent.
  Current transcript results need a session/retention identity beyond item count.
  Diagnostics reentry must request a fresh snapshot after any serialized in-flight
  operation, and old visits must not replace the new view's report.
  Reuse unchanged subtitle lanes by all presentation props, preserving row identity
  and locale subscriptions. When the last row changes, retire its measurement
  callback so a late old-row resize cannot replace the new reading budget.
  Process-stable native capability reads may be shared within one WebView;
  failures must remain retryable and every other window must verify its own IPC.
  Keep pending slider previews stable across older save echoes. Confirmations
  and rollbacks must respect field ownership, external revisions and subsequent
  ordinary settings; a completed iconless application query is a valid result,
  not an instruction to enumerate again.
- All interface text, native controls, tooltips and portaled menus use
  `--mimi-ui-font`. Order CJK fallbacks for the interface language and include
  Windows non-UI family names; do not add a separate stack to a shared tooltip.
- Anchor help to its visible heading, field label or action with a small gap.
  Do not leave an icon-only help row below a list, push it to an unrelated
  far edge, or use a shield to disguise generic help. Credential storage help
  uses the shared labeled `CredentialStorageHelp`; diagnostic privacy help
  stays with the page heading. Inspect all sibling uses when this recurs.
- Credentials use one editable input with an inline eye and paste action. Saved
  secret presence determines whether the eye can read an existing value; a
  usable service configuration alone does not imply a saved optional key.
  Keep localized visible action text, accessible labels and tooltips for the eye. Show stored values
  in that same input only on explicit request; viewing alone is not an edit.
  If a replacement draft exists, the eye toggles that draft without reading or
  overwriting it. Clear loaded values and invalidate pending reads on focus
  loss, hide, close, route change and unmount. Nonsecret configuration values
  load into editable fields locally, never into a secret-containing snapshot.
  Keep editor-only service URLs out of global snapshots. Submit unchanged fields
  as unchanged so displaying a saved address cannot clear its credential. A
  keyless destination stays valid without offering to reveal a nonexistent key.

- Store loaded nonsecret configuration in the actual editable value, never a
  placeholder. Empty fields use concise localized entry hints; concrete examples
  must not look like saved/default values. Long persistent text fields share the
  inline wrapping editor, with selection/editing and validation checked at narrow
  widths. Expansion stays within the field group and must not trigger auto-save.
  Never enable this by inferring that `type="text"` means nonsecret: revealed
  credential fields also use that input type.

- Configuration, custom recognition and translation display names use the shared automatic name
  field: preserve the visible draft, spaces, caret and IME composition while
  saving quietly. Serialize/coalesce writes per field, keep failed drafts with
  inline retry, and update only the requested metadata so an alias cannot
  replay an old configuration name. Keep compact labels single-line;
  expanded editing is explicit.

- A preference with a coalesced save queue must keep that queue in the settings
  window's lifetime when its page can unmount. Recreated or simultaneous controls
  share the latest unsent choice; an older page must not submit it after a newer
  choice. Preserve a legitimate queued choice when leaving without a replacement,
  and keep previews/notifications owned by the currently mounted view.

## Choose feedback by purpose

| Situation | Required behavior |
| --- | --- |
| Copy, refresh, explicit save, export, delete or quit outcome | Shared transient toast; no full-width banner or paragraph that moves page content. |
| Instant preference change, including switches, sliders and color choices | Save quietly on success; show a sanitized failure toast. Do not swallow the rejection or show a success toast for every slider event. |
| Invalid input or failed save with an unsaved field to correct | Keep the draft, error and retry beside that field. Toasts do not replace field validation. |
| Connection check | Keep progress, result and actual request duration beside its triggering action; recognition and translation remain independent. |
| History-list or transcript read failure | Keep Retry beside the content and preserve search, page and reading choices. Clear the error only after that read succeeds; opening a record or starting rename/delete cannot dismiss it. Reject results from older visits. |
| Apple resource queries | Reopening a view starts a fresh readiness check even when the language pair is unchanged. A resource-signature refresh within the same visit keeps current controls mounted and disabled so an ongoing recognition check survives another locale's update. Explicit Retry shows progress immediately and shares an already-pending query for that context. Hidden views and old callbacks cannot launch or overwrite the new visit's query. |
| Ongoing session, device or local-storage problem | Keep the relevant state/error and recovery control visible until resolved. |
| Update download/install/restart state | Keep progress and the next action visible. An up-to-date acknowledgement or failed Releases link uses a toast. |

Use known error labels and localized messages. Never display raw provider/OS
errors, credentials, audio or subtitle content in a notification. Name the
actual failed operation: deleting history is not a history-read failure.

## Reuse the shared implementation

Settings uses [SettingsPrimitives](../../src/windows/settings/controls/SettingsPrimitives.tsx)
for rows, sections and actionable inline feedback, and mounts one
[SettingsToastRegion](../../src/windows/settings/feedback/SettingsToast.tsx) per window.
Use [useSettingsToast](../../src/windows/settings/feedback/useSettingsToast.ts):

- `beginToast()` reserves the notification slot before an asynchronous action.
  The returned notifier reports its result; pass `true` for a failure.
- `runWithToast(action, failureMessage)` handles quiet preference saves.
- New operations replace older notifications. Success expires after three
  seconds, failure after eight; either can be dismissed manually.
- Navigation, native/DOM blur, close, hide and unmount clear notifications.
  Late callbacks must not revive them after those boundaries or a newer action.
- A modal makes the background inert. Keep the same toast inside the active
  dialog so it is visible, announced and dismissible. Preserve the focus trap,
  Tab/Escape handling and the destructive-action confirmation.
- A picker inside a modal must keep its menu inside that modal's interaction
  and focus boundary. A body portal can look correct while inert/background
  interception silently prevents selecting an option. Check pointer selection,
  searchable input, Tab/Shift+Tab and Escape: close the menu first, then the
  dialog on a subsequent Escape. Keep unrelated background controls inert.
- Stop history audio explicitly before detaching its player on navigation,
  source changes or a new capture session. Removing an element or revoking its
  URL alone does not guarantee buffered playback has stopped.

Use each product surface's existing shared feedback mechanism. Do not import
settings UI into the overlay or replace an actionable capture state with a
disappearing notification.

## Cross-page review

Before calling a UI consistency fix complete:

1. Find sibling instances across settings categories, native tray menu and overlay.
   Search shared components, callers, inline feedback, alert/status elements,
   save handlers and catches. Include platform-specific controls and hidden
   editors; a single screenshot is not the scope of the audit.
2. Classify each instance using the table above. Reuse the shared component or
   helper instead of copying a page-specific workaround. Check both success
   and failure, including ignored/rejected save promises.
3. Verify rollback/draft retention and retry, busy/disabled controls, duplicate
   clicks, repeated actions, navigation/unmount and late results. Check toast
   expiry/dismissal and behavior inside an active modal when applicable.
4. Run relevant existing regressions and add focused coverage for new behavior.
   Run `./scripts/check.sh`. For UI changes, inspect the affected instances in
   the signed development app using the [native-test rules](common-regressions.md).
   Keep UI-only fixtures separate from real capture/provider evidence.
5. Review the final diff and report the pages/paths checked plus any intentional
   differences or unverified platform behavior. Update this guide when the
   shared rule changes; record new concrete pitfalls in `common-regressions.md`.

### Desktop subtitle overlay acceptance

Use these platform conventions and WCAG 2.2 criteria as review checks for the
desktop overlay and its WebView controls.

- Keep one quick-control panel for related tasks. Preserve changes on dismissal
  through the existing instant-save flow and report failed saves. At monitor
  edges and enlarged text sizes, fit within usable screen bounds and keep every
  action reachable by scrolling. [Apple HIG Popovers](https://developer.apple.com/design/human-interface-guidelines/popovers), [Apple HIG Layout](https://developer.apple.com/design/human-interface-guidelines/layout)
- Revealed controls must remain operable while the pointer moves from captions
  to the toolbar or into the panel, and while keyboard focus remains inside.
  For additional content shown by hover or focus, such as help, let the pointer
  reach the content and keep it visible while hovered or focused, until
  dismissed or no longer relevant. If it obscures other content, provide a way
  to dismiss it without moving the pointer or focus. [WCAG 2.2 SC 1.4.13](https://www.w3.org/TR/WCAG22/#content-on-hover-or-focus)
- Outside clicks dismiss the panel without also activating an underlying Mimi
  close, clear or settings action. Escape dismisses the active picker or help
  before the panel. Leave Escape to IME composition while it is active. Check
  Tab and Shift+Tab with pickers open and at both ends of the scrolled panel.
  Mimi requires the focused control and its focus indicator to be fully visible.
  [Windows Flyouts](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/flyouts#light-dismiss-behavior), [WCAG 2.2 SC 2.4.11](https://www.w3.org/TR/WCAG22/#focus-not-obscured-minimum)
- Check that actual pointer targets contain a 24 × 24 CSS px square, including
  rounded hit areas. For undersized targets using the spacing exception, a
  24 CSS px diameter circle centered on the target bounds must not intersect
  another target or another undersized target's circle.
  [WCAG 2.2 SC 2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
- Measure contrast on the rendered overlay over light and dark content.
  Check ordinary text at 4.5:1 and essential enabled control/state graphics
  at 3:1 against adjacent colors where the criteria apply.
  [WCAG 2.2 SC 1.4.3](https://www.w3.org/TR/WCAG22/#contrast-minimum), [WCAG 2.2 SC 1.4.11](https://www.w3.org/TR/WCAG22/#non-text-contrast)

Collapsed overlay tooltips must fit the 54px native window and leave its drag,
pause, expand and close buttons uncovered at the minimum width in every UI
language. Use a short gesture hint when the expanded instructions do not fit;
retain a complete accessible action. Verify geometry with the actual overlay
components and confirm the affected gesture in the signed native app.

The locked subtitle control shows a short unlock action and provides the full
name in its tooltip and accessible label. Measure the rendered word against its
available space in every UI language, including with the recording mark present.
The text container can fit inside the button while still clipping the word.

The desktop subtitle background defaults to pure black (`#000000`) with
background opacity 80%, and users can customize both text and background RGB
colors via presets, picker, or `#RRGGBB` HEX input. Preserve explicitly saved
values; background opacity must reach solid fill within the frame at 100%, and
light opaque backgrounds adapt overlay chrome contrast.
