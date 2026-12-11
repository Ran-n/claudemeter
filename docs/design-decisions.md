<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.478081
+ Revised: 	2026/12/10 16:32:38.706068
-->

# claudemeter design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions**

Why claudemeter is built the way it is, and what was considered instead.

---

## D1. Project layout

The approved Rust + gpui skeleton: one workspace, crates grouped by layer under `crates/{app,model,platform,ui,tools}/<crate>`, `members = ["crates/*/*"]`. The group folders are a deliberate deviation from the Cargo reference's advice of a flat `crates/` directory: they let a reviewer see the layer of a crate from its path. Direction, enforced by crate dependencies: `app` → everything; `ui` → `model`, `platform`, gpui; `model` → `model`, `platform`; `platform` → the OS only; `tools` → `model`.

`model/settings` holds the JSON settings file, and `model/usage` the HTTPS client for the usage service, although both do I/O: `platform/` may not depend on the model, and both need the model's types. The pieces with no model knowledge (the credentials file, plain HTTP, the tray, the desktop) are in `platform/`.

## D2. Data source: the usage service behind `/usage`

Claude's plan usage has no public API. Claude Code's `/usage` asks `GET https://api.anthropic.com/api/oauth/usage` with its OAuth sign-in and the header `anthropic-beta: oauth-2025-04-20`; `GET /api/oauth/profile` gives the account, organisation and plan. claudemeter asks the same two, because they hold most of what the claude.ai usage page shows: the session and weekly limits with their reset times, per-model weekly limits, the extra-usage credits, and the weekly breakdown. The usage request adds `?cedar_ember=1`, which adds the plan's limit resets (`cedar_ember.grants`: label, resets left of total, end date) and still returns every other figure. `GET /api/oauth/account` lists the account's memberships; the one whose organisation can use the API but not chat is the linked API organisation, and the membership's creation date is what claude.ai shows as *Linked*. claudemeter never sends the request that uses a reset (`POST /api/organizations/{org}/reset_rate_limits`).

`GET /api/oauth/organizations/{api org}/prepaid/credits` gives the linked organisation's prepaid API credit balance (`balance.money`, minor units); claudemeter shows it, and asks it only with a plain id from the account answer. The monthly credit and its next date (claude.ai's *Monthly credit* and *Next credit*) aren't in any answer this sign-in reaches; on 2026-12-09 every billing path Claude Code knows was checked with GET (`prepaid/credits` and `prepaid/bundles` on both organisations, `overage_credit_grant`, `quirky-lollipop/link-offer`, which answers only `{"status":"ineligible"}`, the account's memberships, and the usage flags `kind_fountain` and `at_wall`). They come from claude.ai's own pages, which need the browser's login; claudemeter doesn't use that. The balance shows a credit once it has arrived.

Rejected: scraping claude.ai (a browser session, cookies and a page that changes); asking the user to paste a token (a second secret to keep).

**Undocumented, so parsed tolerantly.** The answer carries many null fields with code names that change. The parser reads `limits[]` first, whose entries name their own kind, so a new limit shows by its own name without a release; it falls back to `five_hour` and `seven_day` when `limits` is missing. Every field may be absent or null, and costs only its own figure. Money is kept in the service's minor units (`amount_minor`, `exponent`) and only formatted for display. The fixture in `crates/model/usage/tests/fixtures/usage.json` is a real answer (it holds no personal data); `profile.json` is made up.

## D3. Claude Code's sign-in, read-only

claudemeter reads `~/.claude/.credentials.json` (or `$CLAUDE_CONFIG_DIR/.credentials.json`), the `claudeAiOauth.accessToken` and `expiresAt`, on every refresh. It never writes the file and never renews the token: a renewal token may be good for one use only, so renewing it here could sign Claude Code out. An expired token is not sent at all. On a 401 or 403 it reads the file once more (Claude Code may have renewed it meanwhile) and tries again; a second 401 shows *open Claude Code to renew it*, a second 403 (a sign-in without permission to read usage) *sign in again in Claude Code with /login*. The token is wrapped in a type whose `Debug` prints `[hidden]`, and a broken file's parse error keeps only the line and column, so the token can't reach a log.

## D4. Direct connection, not Tor

The user's general rule routes third-party data fetches through Tor. This app is the exception, confirmed by the user on 2026-12-09: the request is the user's own signed-in account asking for its own usage, exactly as Claude Code does from the same IP, and sending an account token over Tor exit nodes could get the account flagged. So `platform/network` is a plain direct HTTPS client, HTTPS-only (plain HTTP only for the updater's debug override in tests).

## D5. Refresh schedule

Every 5 minutes by default; the user can pick 1, 5, 15, 30 or 60 (all within 1–60). After a *429* the next wait doubles for each refusal in a row, up to an hour, and **Refresh now** waits it out too: the button is greyed out, and the tray's opens the window, which says why. The account (plan, linked API organisation and its prepaid balance: up to three requests) is asked with the first refresh, then with every sixth (every 30 minutes by default), and again on the next refresh while it is missing or its last read failed, up to two reads in a row (after that only the regular reads ask, so a part that always fails costs nothing more; an account read refused with *429* goes straight to the regular reads): it changes rarely, and the service is undocumented, so it isn't asked more than needed. When only the linked organisation or its balance couldn't be read, the last values stay for them until the next account read; with no last values to keep, they're asked again on the next refresh, under the same two-in-a-row limit. A failed refresh keeps the last figures on screen with their time and a line saying what to do. The countdowns are redrawn every 30 seconds by the usage tabs themselves, which exists only while the window is open, so nothing redraws while hidden.

## D6. Windows only

The credentials file location was checked on Windows only, and on macOS Claude Code keeps its sign-in in the Keychain. The user chose Windows only (2026-12-09), so `Target::ALL` holds `windows-x86_64` alone and the release has a portable program and an Inno Setup installer. The tray crate keeps its Linux status-notifier code (it compiles only there) for a later port.

## D7. Always on top

GPUI has no switch for an ordinary window to stay on top (its `PopUp` kind is a frameless tool window). The workspace asks the `desktop` crate to call `SetWindowPos(HWND_TOPMOST | HWND_NOTOPMOST)` on the native window whenever the setting changes or a window opens.

## D8. A test clock

The rendered UI tests compare whole screens with baselines, and the countdowns and *Updated* time follow the clock. Under the test driver the session's clock (`session::Clock`) is fixed at the fixture's moment (`stand_in::NOW`) and shows times in UTC instead of the host's zone, so every capture is the same on every machine. The tests count finished refreshes (`meter.refreshes`) instead of comparing times.

## D9. Bar colours

Bars use the theme's `success` colour, `warning` from 75 % and `danger` from 90 %, or the service's own severity when it is higher. Theme roles keep the bars readable in light and dark; the theme's `primary` is near-black in the light theme and read as a disabled bar.

## D10. Asking as Claude Code

The service lists the limit resets only to Claude Code: with claudemeter's own client name it answers `ineligible_reason: "surface"`. So the usage requests go out as Claude Code's command line does, with `User-Agent: claude-cli/<version> (external, cli)` and `x-app: cli`; the user chose this on 2026-12-09, knowing it is a client name that isn't claudemeter's. The version is the newest `*Version` field of Claude Code's `~/.claude.json` (`sign_in::installed_claude_code_version`), so it follows the installed Claude Code, with `usage::CLAUDE_CODE_FALLBACK_VERSION` when that file can't be read. Update checks keep claudemeter's own name.

## D11. The app's own palette and the session gauge

The kit's stock grey theme made claudemeter look like every other kit app. `assets/theme/claudemeter.json` holds a light and a dark palette taken from the app icon (slate surfaces, the gauge's green for normal use, gold and orange for warnings, coral for danger), loaded over the kit's defaults, which fill any colour it leaves out (`ui::apply_theme`). Light mode is a cool grey with white panels rather than a warm paper tone. Every limit is an arc gauge drawn with GPUI paths like the icon's (`meter/src/gauge.rs`); every group sits in the same quiet panel (`ui::panel`), on the usage tabs and in Settings alike. The gauge's figure sits in the middle of the arc as drawn, a quarter radius above the circle's centre, since the arc is open at the bottom; *used* sits in the gap between its ends.

## D12. A wide, low window in tabs

The first layout was one tall column (380 × 640) that scrolled. The user asked for less space per screen and for the width to be used, so the window is 560 × 380 (at least 460 × 340) and split into tabs: Usage, Credits, Resets and Activity in the header, and Settings behind a gear with its own tabs (General, Appearance, Updates, About; About stays inside Settings, as every app's About does). Every limit is the same gauge, side by side, with a short name under it (*Session*, *Week*, *Fable week*), so the weekly limits look like the session; a limit with no reset time yet says *Starts when used* rather than leaving its line out. Side-by-side panels have a basis width and wrap under each other when the window is narrow. `Page` keeps the names older versions saved (`meter`, `settings`), Activity falls back to Usage while the breakdown is turned off (`Settings::shown_page`), and a saved window narrower than the new minimum, from the tall layout, reopens at the new default size where it was. The plan shows its name large in the app's green with the multiple under it (*Max*, *5× usage*), not a badge. Each gauge's tile takes an equal share of the row, so the gauges sit evenly whatever the length of the text under them; a rendered test measures the capture (each figure's ink centred across its arc and just above the circle's centre, equal gaps, the row centred in the window). The figure sits 8 % of the radius above the circle's centre, not in the middle of the arc as drawn (a quarter radius higher): the user found that too high, since the eye takes the ring as closing around its centre. Above the gauges, with two limits or more, one bar shows the nearest limit, the one that stops you first: the fullest, and of two equally full the one starting again later; after it resets, the next refresh brings up the next. The header is the title bar (`appears_transparent`): its empty stretch between the tabs and the icons drags the window (only that stretch, so the tabs keep their clicks), and its X is the system's own close, so it goes to the tray when that setting is on. Layout 2 marks this window, whose content got the title bar's height: a size saved under layout 1 reopens at the default. A saved window records the layout it was sized for (`WindowPlacement::layout`); one from an older layout reopens at the default size, since the tall column's height is wasted space in this one. The organisation is left out when it is only the default one named after the person (*ada@example.com's Organization*).

## D13. Unsafe code only in `platform/desktop`

The workspace forbids `unsafe`. `platform/desktop` relaxes that to `deny`, so each Win32 call it needs (attaching to the parent console, window stacking and cloaking, the installer's running mark, the error dialog before any window, running itself with administrator rights for an update, and, behind the `test-window` feature, capturing another window and the real-input tests' mouse and keyboard) carries its own `#[expect(unsafe_code, reason = …)]` and a `SAFETY` note. No other crate may use `unsafe`. Rejected: a crate per call (shallow crates for a line each).

## D14. Dependencies the layer rule doesn't list

- `model/update` → `platform/desktop`: allowed by the layer rule (`model` → `platform`), listed because the updater's rules now call the swap, the write probe and the elevated run directly.
- `tools/ui-tests` → `platform/desktop` (feature `test-window`): the rendered and real-input tests capture, click and move the real app's window, which is operating-system access. Test tools aren't shipped, and the feature keeps that code out of the app.
- `ui/settings` → `ui/updates`: Settings › Updates shows the updater's own section and status line, the same component the banner uses. Moving it to `ui/shared` would pull the updater's model into the crate every screen depends on.
- The rendered UI tests live in `tools/ui-tests`, not `app/claudemeter/tests`: they need their own binaries (`harness = false`), their baselines and helpers, and a dependency (`test-window`) the app must never have.

## D15. Installed copies update by swapping the program

An in-app update replaces `claudemeter.exe` in place for a portable copy and an installed one alike; it never runs the new installer. The next start brings the installed-app record up to the new version (`update::registration`). So a change to the installer itself (shortcuts, registry, files besides the program) reaches only people who run the new installer; any such change must also be made by the app at start, or it doesn't reach users who updated in-app. Chosen because the per-user install needs no administrator rights and the swap is one verified step; rejected: running the installer silently (a second program to trust, and a window that flashes).

**A folder the user can't write.** Before swapping, the app tries to create a file beside its program. Only *access denied* means the folder needs administrator rights (an admin may have put a portable copy in `C:\Program Files`); then it runs its own program once with administrator rights (`ShellExecuteExW`, `runas`) as `--replace-installed <download>`, and waits for it. That helper runs before any window, log or lock, and trusts nothing it is given: the program it replaces is its own; the download must be a plain file (not a link) named `claudemeter-update-*`, directly in a folder that isn't a link; the `.minisig` beside it must be signed by a release key built into the program, and its trusted comment must name this build's portable file for a version newer than the running one. Only then is a copy made beside the program, checked against the signed BLAKE3 and the signature's BLAKE2b-512, and swapped in. Nothing is ever run elevated from the new file: the all-users installed-app record gets the version from the signed comment. Without that chain, another program running as the user could have used claudemeter's prompt to replace any file as administrator. The helper exits 0 (done), 1 (refused or failed) or 3 (swapped, record not updated; not 2, the command line's usage error), and for 3, and for a 1 after the download passed its file checks, leaves a one-line reason beside the download for the app's log (a refused path gets none: writing next to it would be writing where the caller chose). Saying no to the prompt is reported as *no permission*. While it runs, the banner says the update is being installed and Cancel is gone: once the install step starts it finishes. The download's own folder is used, not the administrator account's: approving with another administrator's password runs the helper as that account.

**The swap.** The new program is always copied whole beside the old one and checked first; then the old one moves aside (`.old`) and the copy in, and the old one is put back if that fails. The direct route deletes the old file after exit (`self_delete_at`); the elevated route has Windows delete it at the next Windows restart (reboot) (`MoveFileExW`, `MOVEFILE_DELAY_UNTIL_REBOOT`), as a self-delete from an elevated process would run a copy from the user's Temp folder as administrator. Leftovers (`.new`, `.old`, `.probe`) are cleaned at start; one an unprivileged run can't delete is logged at info. claudemeter never shipped an all-users installer, so the "copy left behind" offer of the updater standard doesn't apply.

**Settings from a newer version.** The settings file carries a `version` (1 today). A copy that meets a newer one loads what it understands, and checks for updates at once, whatever the automatic setting and ignoring a skipped version; a failed check only changes the Settings line. Saving writes its own version and drops what it doesn't know: an older copy can't keep a newer one's settings it has no names for.

The installer closes a running copy itself (`CloseApplications=force`: the tray app has no window to ask). The uninstaller can't, so it checks the app's running mark (the `claudemeter-running` mutex, `desktop::RunningMark`) and asks the user to quit from the tray first; a silent uninstall stops with an error instead of leaving half the files.

## D16. The single-instance port file

A running copy listens on a loopback port and writes it to a file, so a second launch can ask it to show its window. After a crash the file stays; the next start replaces it. Any local program that reads the file can only ask for the window to be shown, the one thing the listener does, so the file isn't protected further.


## D17. Dependency advisories we can't act on

`cargo audit` reports no vulnerabilities (the one found before 0.1.0, RUSTSEC-2026-0620 in `curve25519-dalek` 4, was fixed by moving to `ed25519-dalek` 3). It still warns about 11 crates, all brought in by the toolkit, none by a choice of ours: `paste`, `instant`, `rustybuzz`, `ttf-parser` and `rustls-pemfile` through `gpui-kit` (its components, text shaping, SVG and asset loading); `glib`, `proc-macro-error`, `zbus_names`, `zvariant` and `zvariant_derive` through the Linux tray and accessibility crates, which a Windows build doesn't compile; and `chrono`, unmaintained, which `gpui` itself depends on, so dropping it from our own crates wouldn't remove it. They're rechecked at every release; a warning that becomes a vulnerability blocks it.
