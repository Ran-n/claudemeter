<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.935149
+ Revised: 	2026/12/10 16:32:37.947692
-->

<div align="center">

<img src="assets/icon/claudemeter.svg" width="160" alt="claudemeter's icon: a gauge whose needle sits past the middle, over two progress bars">

# claudemeter

### Your Claude plan usage, always one glance away

A small Windows app for people on a Claude plan. It shows how much of your current session and of your week you've used, when each one resets, your per-model limits, your extra-usage credits, the limit resets you have left and your linked API organisation. It sits in the tray, so you never have to open a settings page in the browser again.

<a href="https://github.com/Ran-n/claudemeter/releases/latest"><img src="assets/badges/download.svg" alt="Download for Windows"></a>

<a href="https://github.com/Ran-n/claudemeter/releases"><img src="assets/badges/github-releases.svg" alt="GitHub releases"></a>
<a href="https://gitlab.com/Ran-n/claudemeter/-/releases"><img src="assets/badges/gitlab-releases.svg" alt="GitLab releases"></a>
<a href="https://codeberg.org/Ran-n/claudemeter/releases"><img src="assets/badges/codeberg-releases.svg" alt="Codeberg releases"></a>

<a href="https://github.com/Ran-n/claudemeter/releases/latest"><img src="https://img.shields.io/github/v/release/Ran-n/claudemeter?include_prereleases&label=version" alt="Latest version"></a>
<a href="#download-and-install"><img src="assets/badges/platforms.svg" alt="Runs on Windows 10 and 11"></a>
<a href="LICENSE"><img src="assets/badges/license.svg" alt="License: PayBack License v2.0"></a>
<a href="#questions"><img src="assets/badges/languages.svg" alt="In English and Spanish"></a>

<img src="assets/screenshots/meter.svg" width="560" alt="claudemeter's wide, low window: tabs for Usage, Credits, Resets and Activity; the account with its plan, Max, and 5× usage under it; then the nearest limit, the week at 44.1%, as one bar; then three matching arc gauges side by side, the session (24.7% used, resets in 1 h 49 min), the week (44.1%) and the Fable week (0%)">

[Why](#why-claudemeter) · [A closer look](#a-closer-look) · [A day with it](#a-day-with-claudemeter) · [Download](#download-and-install) · [Getting started](#getting-started) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [From source](#run-from-source) · [Technical details](#technical-details)

</div>

> [!NOTE]
> Early days: claudemeter works and is tested on Windows, but it reads a usage service Anthropic doesn't document, so a change on their side can break it until an update follows. See the [changelog](CHANGELOG.md) for what each version brings.

---

## Why claudemeter?

Your plan's limits live on a web page you have to open, sign in to and refresh. claudemeter shows the same figures in a small window and in the tray, and keeps them current by itself.

- **Every limit in one place.** The current session, the week across all models, each model's own weekly limit, your extra-usage credits, and the limit resets your plan has granted.
- **Knows when you get them back.** Each limit shows how long until it resets, counting down while you watch.
- **Out of the way.** It lives in the tray. Hover the icon to see your session and week, or click it for the full window. It can stay above other windows and start when you log on.
- **No new sign-in.** It uses Claude Code's own sign-in on your computer and only reads it: it never asks for your password.
- **Polite to the service.** It asks every 5 minutes by default (1, 5, 15, 30 or 60, your choice). If the service asks it to slow down, it waits longer.

---

## A closer look

The window has four tabs, switched from its header, and **Settings** behind the gear.

| Page | What it's for |
|---|---|
| **Usage** | Your account and plan, the nearest limit as one bar, and a gauge per limit with its reset countdown |
| **Credits** | Your extra-usage credits and your linked API organisation |
| **Resets** | The limit resets your plan grants, how many are left and until when |
| **Activity** | Where the week's usage went |
| **Settings** (the gear) | General, Appearance, Updates and About, each its own tab |

<table>
<tr>
<td align="center" width="50%"><img src="assets/screenshots/meter.svg" width="300" alt="The Usage tab with matching gauges for the session, the week and the Fable week"><br><b>Usage</b><br>Every limit, with its reset time</td>
<td align="center" width="50%"><img src="assets/screenshots/settings.svg" width="300" alt="Settings › General: refresh interval, always on top and the breakdown beside the tray and logon options"><br><b>Settings</b><br>Refresh interval, on top, tray and logon</td>
</tr>
<tr>
<td align="center" width="50%"><img src="assets/screenshots/meter-es.svg" width="300" alt="The Usage tab in Spanish"><br><b>En español</b><br>The whole app is in English and Spanish</td>
<td></td>
</tr>
</table>

The gauges and bars turn amber from 75 % and red from 90 %, or sooner if the service itself flags a limit. When a refresh fails, the last figures stay on screen with the time they came in, and a line says what went wrong and what to do.

---

## A day with claudemeter

1. You log on. claudemeter starts in the tray (if you switched **Start at logon** on) and fetches your usage within a second.
2. Mid-morning you hover the tray icon: *Session 24.7% · Week 44.1%*. Plenty left.
3. After a long Claude Code run you click the icon. The session bar is amber at 78 % and says **Resets in 1 h 49 min**, so you leave the big refactor for after lunch.
4. Your extra-usage credits read **0.00 EUR of 17.00 EUR this month**, switched off, so you know nothing is being charged.
5. You close the window. With **Keep running in the tray when I close the window** on, it keeps counting in the background.

---

## Download and install

Get it from the [latest release](https://github.com/Ran-n/claudemeter/releases/latest) (also on [GitLab](https://gitlab.com/Ran-n/claudemeter/-/releases) and [Codeberg](https://codeberg.org/Ran-n/claudemeter/releases)).

| System | File | What it is |
|---|---|---|
| Windows 10 (1809+) and 11, 64-bit | `claudemeter-<version>-windows-x86_64-setup.exe` | **The installer. Pick this one.** Installs for you only, no administrator password, adds a Start menu entry (a desktop shortcut if you want one) and an uninstaller |
| Windows 10 (1809+) and 11, 64-bit | `claudemeter-<version>-windows-x86_64-portable.exe` | The same program as one file that runs from wherever you put it; installs nothing |

claudemeter updates itself: it checks GitHub and GitLab, and installs an update only after checking its signature. Your settings survive updates and uninstalling.

> [!NOTE]
> Windows: the program isn't code-signed for Windows, so SmartScreen may warn the first time. Choose **More info › Run anyway**. Every download is signed with claudemeter's own release key; see below.

<details>
<summary>Check that a download is genuine</summary>

Each file comes with a `.b3` checksum and a `.minisig` signature.

```sh
b3sum --check claudemeter-<version>-windows-x86_64-setup.exe.b3
gh attestation verify claudemeter-<version>-windows-x86_64-setup.exe --repo Ran-n/claudemeter
minisign -Vm claudemeter-<version>-windows-x86_64-setup.exe -P RWQR5265X+aHgnkBZ1nIn9juqAksGayWZJbmZGbt8DfvyU1dAPPHnfag
```

The release keys, signing key first and backup second (a signature by either is valid):

```
RWQR5265X+aHgnkBZ1nIn9juqAksGayWZJbmZGbt8DfvyU1dAPPHnfag
RWQk7QaKRWCFnkh4t4RNvVlyR0P6+/q9wyROqAS3vio2mPWT+ZLUg76D
```

</details>

---

## Getting started

1. Install [Claude Code](https://code.claude.com) and sign in to it with your Claude account (run `claude` once and follow the sign-in). claudemeter uses that sign-in.
2. Download and run the installer from the table above.
3. Open **claudemeter** from the Start menu. Your usage appears within a second.
4. In **Settings**, pick how often to refresh, and switch on **Start at logon** and **Keep running in the tray when I close the window** if you want it always there.

The [user guide](docs/user-guide.md) explains every figure and setting, and what to do when something goes wrong.

---

## Privacy and your data

- **No account of its own, no telemetry.** claudemeter talks only to Anthropic's usage service (`api.anthropic.com`), and to GitHub and GitLab to check for updates.
- **Read-only use of your sign-in.** It reads Claude Code's sign-in file to ask for your usage and never writes it, never renews it and never sends it anywhere else. The token never appears in its logs.
- **What it keeps.** Your settings in `%APPDATA%\Breren\claudemeter\config\settings.json`, a log (one file a day, the last 14) in `%APPDATA%\Breren\claudemeter\data\logs`, and update downloads (deleted once installed) in `%LOCALAPPDATA%\Breren\claudemeter\cache\updates`. Your usage figures stay in memory and are gone when it quits.
- **What Anthropic sees.** The same requests Claude Code makes for `/usage`, from your computer and under Claude Code's own client name (the service lists limit resets only to Claude Code). claudemeter only reads: it never uses a reset or changes anything on your account.

---

## Questions

<details><summary><b>Is it free?</b></summary>

Yes, for personal and other non-commercial use. Commercial use shares revenue with the people who made it; see the [license](LICENSE).
</details>

<details><summary><b>Do I need an account or a key?</b></summary>

You need a Claude plan and Claude Code signed in on the same computer. claudemeter has no account of its own.
</details>

<details><summary><b>Which plans does it work with?</b></summary>

Any plan whose usage the Claude settings page shows, as long as Claude Code is signed in with it. It was built and tested on a Max plan; it shows whichever limits the service reports for your account, including ones it doesn't know yet, by their own name.
</details>

<details><summary><b>Which computers does it run on?</b></summary>

Windows 10 (version 1809 or later) and Windows 11, 64-bit.
</details>

<details><summary><b>Is it made by Anthropic?</b></summary>

No. It is an independent app; Claude is a trademark of Anthropic. It reads a service Anthropic doesn't document, which can change without notice.
</details>

<details><summary><b>How do I update it?</b></summary>

It checks for updates by itself and offers them in a bar at the top; **Settings › Updates** has **Check now**.
</details>

<details><summary><b>It says Claude Code's sign-in has expired. What now?</b></summary>

Open Claude Code (run `claude` and send any message); it renews its sign-in, and claudemeter picks it up on its next refresh. More in the user guide's [Troubleshooting](docs/user-guide.md#troubleshooting).
</details>

<details><summary><b>What does the name mean?</b></summary>

A meter for Claude: it measures how much of your plan you've used.
</details>

<details><summary><b>How do I report a problem?</b></summary>

See [Reporting Bugs](CONTRIBUTING.md#reporting-bugs), then open an issue on [GitHub](https://github.com/Ran-n/claudemeter/issues), [GitLab](https://gitlab.com/Ran-n/claudemeter/-/issues) or [Codeberg](https://codeberg.org/Ran-n/claudemeter/issues).
</details>

---

## Run from source

You need [Rust](https://rustup.rs) (the version in `rust-toolchain.toml` installs by itself) and Windows.

```sh
git clone https://github.com/Ran-n/claudemeter.git
cd claudemeter
cargo run
```

**Test it:** `cargo test --workspace`

**Rendered UI tests:** `cargo build -p claudemeter && cargo test -p claudemeter-ui-tests --test rendered`

**Build it:** `cargo build --release -p claudemeter`

The [development guide](docs/development.md) covers the layout, the tests and releases.

---

## Contributing

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in [CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

---

## Technical details

| Document | What's in it |
|---|---|
| [User guide](docs/user-guide.md) | Every figure and setting, and troubleshooting |
| [Development guide](docs/development.md) | Layout, building, tests, releases and signing |
| [Design decisions](docs/design-decisions.md) | Why claudemeter is built the way it is |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report problems and send changes |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |
| [CONTRIBUTORS](CONTRIBUTORS) | Who made it, and the revenue shares |

**Built with** Rust, [GPUI](https://www.gpui.rs) and [GPUI Kit](https://crates.io/crates/gpui-kit), Inno Setup.

**Credits:** badges by [shields.io](https://shields.io) with [Simple Icons](https://simpleicons.org) logos (CC0).

---

## License

[PayBack License (PBL) v2.0](LICENSE): free for personal and non-commercial use; commercial use shares revenue with the contributors.

---

<div align="center">
<a href="https://breren.com"><img src="assets/branding/breren-logo.svg" width="56" alt="Breren's logo: a hill fort seen from above"></a>

Made by **[Breren](https://breren.com)**
</div>
