<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.533941
+ Revised: 	2026/12/10 16:06:02.260405
-->

# claudemeter development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

How claudemeter is laid out, built, tested and released. New here? Read [Repository layout](#repository-layout), then run the commands in [Build and test](#build-and-test).

[Clone](#clone) · [Repository layout](#repository-layout) · [Build and test](#build-and-test) · [Rendered UI tests](#rendered-ui-tests) · [App icon](#app-icon) · [Releases](#releases)

---

## Clone

| Forge | HTTPS | SSH |
| --- | --- | --- |
| GitHub | `https://github.com/Ran-n/claudemeter.git` | `git@github.com:Ran-n/claudemeter.git` |
| GitLab | `https://gitlab.com/Ran-n/claudemeter.git` | `git@gitlab.com:Ran-n/claudemeter.git` |
| Codeberg | `https://codeberg.org/Ran-n/claudemeter.git` | `git@codeberg.org:Ran-n/claudemeter.git` |

---

## Repository layout

One Cargo workspace; crates are grouped by layer (see [design decisions D1](design-decisions.md#d1-project-layout)).

| Crate | Package | What it does |
| --- | --- | --- |
| `app/claudemeter` | `claudemeter` | Composition root: CLI, logging, wiring, the window's life, the tray, the updater's OS pieces, the test driver |
| `model/usage` | `claudemeter-usage` | The usage service: tolerant parsing of limits, credits and account; the HTTPS client with the sign-in; the refresh back-off |
| `model/settings` | `claudemeter-settings` | Every setting, and the JSON settings file |
| `model/update` | `claudemeter-update` | The in-app updater's rules: release check, signatures, verified download, self-replacement, installed-app record |
| `platform/sign-in` | `claudemeter-sign-in` | Reads Claude Code's credentials file, read-only, never printing the token |
| `platform/network` | `claudemeter-network` | A small direct HTTPS client with named failures |
| `platform/desktop` | `claudemeter-desktop` | Program swap, detached launch, installed-app record, start at logon, keeping the window on top, test-window capture |
| `platform/tray` | `claudemeter-tray` | The tray icon and its menu |
| `platform/single-instance` | `claudemeter-single-instance` | One running copy per user |
| `ui/session` | `claudemeter-ui-session` | The running state: latest usage, refresh timer, settings, hidden mode |
| `ui/meter` | `claudemeter-ui-meter` | The usage tabs: Usage, Credits, Resets, Activity |
| `ui/settings` | `claudemeter-ui-settings` | Settings in its tabs: General, Appearance, Updates, About |
| `ui/updates` | `claudemeter-ui-updates` | The update banner and Settings › Updates |
| `ui/workspace` | `claudemeter-ui-workspace` | The window shell: header, notices, theme, on top |
| `ui/shared` | `claudemeter-ui-shared` | Translations, formats, theme, small controls |
| `tools/sign` | `claudemeter-sign` | Release signing |
| `tools/asset-name` | `claudemeter-asset-name` | Release file names for CI |
| `tools/ui-tests` | `claudemeter-ui-tests` | Rendered UI tests and the README screenshots |
| `tools/test-forge` | `claudemeter-test-forge` | A local stand-in for GitHub and GitLab |

Other folders: `assets/icon` (the icon's SVG source and its renders), `assets/theme` (the light and dark palettes), `assets/branding` (Breren's logo), `assets/badges` and `assets/screenshots` (the README's images), `packaging/windows` (Inno Setup script, build and test scripts), `packaging/icon` (icon renderer), `.github/workflows/` (`ci.yml` on every push, `release.yml` on a tag).

---

## Build and test

```sh
cargo run                                   # the app (a build from source: it never updates itself)
cargo test --workspace                      # every unit and integration test
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p claudemeter-ui-tests --test rendered --test desktop_real -- -D warnings   # --all-targets skips test = false targets
cargo fmt --all                             # width 120, see rustfmt.toml
```

The command line (`--help`, `--version`, `--minimized` and its errors) is in English only: it's for scripts and developers, while everything a user meets in the window, the tray and the start-up dialogs is translated.

A debug build opens a terminal beside its window, for the log; a release build (what the releases ship) opens none (`windows_subsystem` in `crates/app/claudemeter/src/main.rs`).

`CLAUDEMETER_HOME=<folder>` keeps the app's settings, logs and cache under that folder instead of your own. `LOG_LEVEL=debug` logs more.

Debug builds also read these, so the updater and the UI can be tested end to end; release builds ignore them:

| Variable | Effect |
| --- | --- |
| `CLAUDEMETER_RELEASE_TARGET=windows-x86_64` | act as a release build |
| `CLAUDEMETER_UPDATE_SOURCES=<github-url>\|<gitlab-url>` | ask these instead of the forges; plain HTTP allowed |
| `CLAUDEMETER_UPDATE_KEY=<public key>` | trust this key (minisign form or hex) instead of the built-in ones |
| `CLAUDEMETER_UPDATE_DIR=<folder>` | download updates here |
| `CLAUDEMETER_UPDATE_REPLACE=<file>` | an update replaces this file instead of the running program, and the restart is reported, not done |
| `CLAUDEMETER_UI_TEST=1` | the rendered UI test driver: stand-in usage and a fixed clock, no automatic update checks, no tray icon, the logon entry left alone |
| `CLAUDEMETER_UI_TEST_TRAY=1` | with the driver: show the real tray icon, for the real-input tests that click it |

The clean-code limits (functions 40 lines, 4 parameters, nesting, no boolean flag parameters, reasons on every `#[expect]`) are Clippy lints, set in `Cargo.toml` and `clippy.toml`.

---

## Rendered UI tests

The real app in its test-driver mode, showing the stand-in usage (`crates/model/usage/tests/fixtures/`, with a made-up account) at a fixed time shown in UTC, in a scratch folder under `%PUBLIC%\claudemeter-tests`, never under your profile. Its window is cloaked: it renders and takes clicks but never shows, takes the focus or appears in the taskbar. Clicks are posted to the window, never made with the real mouse; captures use `PrintWindow`. The updater cases reach only a local stand-in for GitHub and GitLab. Windows only.

```sh
cargo build -p claudemeter                                       # the tests refuse an app older than its source
cargo test -p claudemeter-ui-tests --test rendered               # every case
cargo test -p claudemeter-ui-tests --test rendered -- hidden     # only cases whose name contains "hidden"
```

| Variable | Effect |
| --- | --- |
| `CLAUDEMETER_SHOW_TEST_WINDOW=1` | show the window while the tests run |
| `CLAUDEMETER_UPDATE_BASELINES=1` | rewrite the baselines instead of comparing |

What runs: every tab (Usage, Credits, Resets, Activity, and Settings' General, Appearance, Updates and About) in light and dark at the default and the minimum size, and in Spanish (also at the minimum size, where the longer words clip first), each checking the window's size, the scheme's background, text contrast of at least 4.5:1, the header's controls and nothing past the right edge, plus a baseline in `crates/tools/ui-tests/baselines/`; all of About at once; the gauges' figures centred on their arcs and the gauges evenly spread, measured on the capture; the About pictures; clicking the header's tabs and gear, Settings' tabs, and Refresh; hidden mode (the button, closing, the tray's events, `--minimized`, a second launch); and the updater (Settings before a check, the offer, install and restart, skip, cancel and quit mid-download, quit during a hanging check, wrong signature, wrong checksum).

A failed comparison writes `<name>-actual.png` and `<name>-diff.png` under `target/ui-test-output/`. To approve an intended change, rerun with `CLAUDEMETER_UPDATE_BASELINES=1` and open every rewritten baseline: only the intended part changed, no text is clipped or overlapping, nothing personal is on screen. Then regenerate the README screenshots from them: `CLAUDEMETER_UPDATE_BASELINES=1 cargo test -p claudemeter-ui-tests --lib` (a test fails while they differ).

**Real input (opt-in).** What only the real mouse and keyboard can prove runs in its own binary, never by default: the system's title-bar drag and border resize (and that the window reopens there), the first click on a window without the focus, the gear's tooltip on hover, and the tray icon's left click and menu. It shows the window, moves the real pointer for about a minute (put back afterwards) and refuses to press anywhere but over the app's window or the taskbar. Run it before every release, with nobody at the computer:

```sh
cargo build -p claudemeter && cargo test -p claudemeter-ui-tests --test desktop_real
```

The tray case needs claudemeter's icon on the taskbar, not in the hidden icons; otherwise it fails as *unverified* and says so.

The driver (`crates/app/claudemeter/src/driver.rs`) exists only in debug builds started with `CLAUDEMETER_UI_TEST=1`; it reads one JSON command per line, answers `@@{…}`, and refuses to report any state that names the person running the tests.

---

## App icon

`assets/icon/claudemeter.svg` is the source. After changing it, run `python packaging/icon/render.py` (needs Inkscape on PATH and Pillow) to redraw `claudemeter-256.png`, `claudemeter-512.png` and `claudemeter.ico`, then rerun the rendered UI tests (About shows the icon; its gold hub is the test's marker). The build embeds the `.ico` as icon resource 1 (`crates/app/claudemeter/build.rs`), which GPUI uses for the window and taskbar; the tray uses the 256 px PNG. The same resource gives the program its details in Explorer (version, *Breren* as company): `resources/windows/claudemeter.rc` is a template whose `@VERSION@`-style fields `build.rs` fills from the manifest, and the installer test checks them. It has no file header: the resource compiler reads `#` lines as directives.

---

## Releases

claudemeter supports Windows only, so each release has two programs, each with a `.b3` checksum and a `.minisig` signature: 6 files.

| Runner | Target | Portable | Installer |
| --- | --- | --- | --- |
| `windows-2022` | `windows-x86_64` | `claudemeter-X.Y.Z-windows-x86_64-portable.exe` | `claudemeter-X.Y.Z-windows-x86_64-setup.exe` (Inno Setup 6, per user) |

The names come from one function (`update::asset_name`); CI gets them from `claudemeter-asset-name <target> portable|setup`. A release build is compiled with `CLAUDEMETER_RELEASE_TARGET=windows-x86_64`.

**The installer, locally** (Inno Setup 6: `winget install JRSoftware.InnoSetup`):

```powershell
$env:CLAUDEMETER_RELEASE_TARGET = 'windows-x86_64'; cargo build --release -p claudemeter
powershell -File packaging\windows\build-installer.ps1      # → dist\…-setup.exe
powershell -File packaging\windows\test-installer.ps1       # install, reinstall, over a running copy, uninstall; checks each
```

The test script refuses to run beside a real installation, installs into a scratch folder under `target/`, and deletes nothing outside `target/`. It uses the real per-user installed-app record and shortcuts while it runs, and removes them; your own start-at-logon entry is put back. It refuses to run while claudemeter runs, so don't run it beside the rendered or real-input tests: their copies hold the same running mark (`claudemeter-running`), and the uninstaller then refuses (exit code 1). It also starts the installed program in the tray on a scratch home, to check that Setup closes a running copy and that Uninstall refuses until it quits.

**Steps:**

1. Run every test group (`cargo test --workspace`, the rendered tests, the real-input tests and `test-installer.ps1`), update `CHANGELOG.md`, bump the version in `Cargo.toml`, commit, and push the tag `vX.Y.Z` to GitHub.
2. The `release` workflow checks the tag against `Cargo.toml` and that `CHANGELOG.md` has its section, runs the `ci` checks (format, Clippy, tests), builds, builds and tests the installer, writes and checks the `.b3` files with a pinned `b3sum`, attests the build provenance, and opens a **draft** release with the version's changelog section (it fails on a missing section or a file count other than 4).
3. Download the draft's files; `b3sum --check` each `.b3` and `gh attestation verify <file> --repo Ran-n/claudemeter` each program. Sign nothing that fails either check.
4. From the tag's checkout, sign both programs (not the `.b3` files), then check them:

   ```sh
   files=$(ls dist/claudemeter-X.Y.Z-* | grep -v -e '\.b3$' -e '\.minisig$')
   gpg --batch -q --pinentry-mode error -d ~/.release-keys/claudemeter-release-signing.key.gpg \
     | cargo run -q -p claudemeter-sign -- sign - $files
   cargo run -q -p claudemeter-sign -- verify $files
   ```

   Another maintainer keeping the key in KeePassXC pipes it instead: `keepassxc-cli show -s -a Password <db> "<entry>" | claudemeter-sign sign - …`. Sign from Bash, not Windows PowerShell 5.1 (it re-encodes piped text).
5. Upload the two `.minisig` files to the draft, attach the full set of 6 files to the GitLab and Codeberg releases (GitLab must have everything: the updater asks it on every check), then publish the GitHub draft. The updater only sees published releases, and offers nothing without its `.minisig`. Codeberg caps release files per account (1.5 GiB, `GET /api/v1/user/quota`); when an upload is refused with *quota exceeded*, free space only from this repo's older releases (oldest first, never its latest), and if that isn't enough leave the Codeberg release with its notes and a line pointing to the GitHub release. 0.1.0 is like that: Codeberg has only its portable program.

**The elevated helper.** `claudemeter --replace-installed <download>` is what the app runs with administrator rights when its folder isn't writable. It takes nothing on trust: it replaces only its own program, and only with a download whose `.minisig` a built-in release key signed for a newer version of this build's portable file (design decisions, D15). It exits 0 (done), 1 (refused or failed) or 3 (swapped, but the all-users installed-app record wasn't updated; 2 stays the usage error), writing the reason to `<download>.reason` for 3, and for 1 once the download itself passed its file checks. It isn't for people to run.

**Release keys.** The two public keys are built into the app (`crates/model/update/src/signature/keys.rs`, signing key first) and published in the README, which a test compares. The signing key's secret lives only GPG-encrypted in `~/.release-keys/` and in the maintainer's password manager; the backup key's secret only in the password manager. Neither ever goes in the repo, CI or a forge. If the signing key is lost or stolen: sign the next release with the backup key, and in that release replace the built-in keys with the backup key and a new one; ship it at once.
