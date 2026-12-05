# PI-Desktop local access fork

This repository belongs to Coder42Y. It is not an official upstream release.
Original notices and the LGPL-3.0 license are preserved; see [LICENSE](LICENSE).

## Integration

`0.24.0-local.2` integrates upstream stable `v0.24.0` (`516814bf5`) and the
fixes in the published `v0.24.0-local.1` tag. This brings in LAN WebUI, File
Manager drag-to-reference, session context, and worker completion batching.
The host migration reconciles the upstream and fork schema 35 layouts before
adding both features under schema 37.

Reapplied on top of that upstream tree:
- Quote a selected model reply into the composer. The quote stays separate from
  the draft, can be removed alone, and is sent as an explicit quotation.
- SSH owner previews of an explicit absolute file outside the project. Relative
  paths, listing, search, instructions and tools stay inside the project. A
  remote preview does not open the local file manager or OS.
- Conversation-wide external filesystem write consent. Explicit Read/Glob/Grep
  outside the project needs no app-level path consent. External Write/Edit,
  an Edit move destination, and every Bash still need one Host-issued
  filesystem-write grant for that conversation on that local or SSH machine,
  even in Auto. A local grant does not authorize another machine. Model
  arguments cannot set `allowExternalWrites`.
- Update discovery stays on `Coder42Y/pi-desktop-local-access`, channel `local`.
  It does not follow `vastsa/PI-Desktop`.
- The `plugins/ssh-upload` plugin and its tests.
- The manual fork release workflow and custom-update release check.

Not replayed yet. Upstream already replaced these, or the host code they patched
has been rewritten:
- Disk-root viewing of every directory. Upstream ADR 0339 now opens an exact
  absolute local file outside managed roots. Directories outside those roots
  stay unreachable.
- Explicit file links and background Bash. Both are in upstream, and background
  jobs can optionally continue the original session.
- Workspace session messaging. Upstream ADR 0239 already owns cross-session
  send, status, result and completion. The old fork `workspace.rs` is not
  replayed.

Local tags must match `vX.Y.Z-local.N`. The updater rejects any other version
or tag. The primary downloads are Windows x64 NSIS, Apple Silicon macOS DMG,
Linux arm64 AppImage and a source tarball. Keep the platform feeds, update
payloads, and matching Linux arm64/x64 pi-host bundles and checksums. The
fork workflow builds Windows/macOS and Linux x64 pi-host; the Linux arm64
AppImage, pi-host and source archive are assembled on the release server.
