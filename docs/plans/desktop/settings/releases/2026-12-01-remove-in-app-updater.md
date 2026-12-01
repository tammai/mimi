# Remove the in-app updater

Status: accepted (2026-12-01)

## Decision

This fork has no in-app updater. Mimi never checks for, downloads or installs
updates from any server. Settings → General shows the running version and a
button that opens the fixed `https://github.com/tammai/mimi/releases/latest`
page in the system browser; users install new versions manually.

## Why

The inherited updater trusted the upstream author's release endpoint and
signing key. A fork build would offer to replace itself with upstream binaries,
so a single compromised or unwanted upstream release could run arbitrary code
with access to the locally stored provider credentials. Repointing the updater
to the fork would require a fork-owned signing key and published signed
releases before any check could succeed.

## Scope

- Removed `tauri-plugin-updater`, `tauri-plugin-process`, their capabilities,
  the `plugins.updater` endpoint/public key and `createUpdaterArtifacts`.
- Removed the Rosetta update-target selection, Windows updater staging cleanup
  and the portable/Linux-package detection commands that only served update
  routing.
- Removed the Settings update flow, release-notes rendering and their copy.
- Releases contain only the platform packages and `SHA256SUMS.txt`; no
  `.sig` files, `.app.tar.gz` archives or `latest.json`.
- In-app GitHub links (releases page, issue reporting) point to `tammai/mimi`.

The superseded updater design records remain in Git history.
