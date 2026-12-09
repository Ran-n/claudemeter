<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.580906
+ Revised: 	2026/12/09 18:03:37.572944
-->

# claudemeter user guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

This guide explains what claudemeter shows, every setting, and what to do when something goes
wrong. New here? Start with [Getting started](../README.md#getting-started) in the README.

[Before you start](#before-you-start) · [The usage page](#the-usage-page) · [The tray](#the-tray) · [Settings](#settings) · [Updates](#updates) · [Troubleshooting](#troubleshooting) · [Help](#help)

---

## Before you start

claudemeter reads your usage with Claude Code's sign-in, so Claude Code must be installed and
signed in on the same Windows account. It reads the file Claude Code keeps at
`%USERPROFILE%\.claude\.credentials.json` (or in `%CLAUDE_CONFIG_DIR%` when that is set). It
never changes that file and never renews the sign-in itself; Claude Code does that whenever you
use it. It also reads which Claude Code version you run (from `%USERPROFILE%\.claude.json`),
because it asks for your usage under Claude Code's name.

---

## The usage page

From the top:

- **Account:** your name with your plan beside it (for example *Max plan (5×)*), your e-mail and organisation.
- **Current session:** the rolling five-hour limit, as a gauge with the share used in the middle
  of the arc and *used* between its ends, and beside it how long until it resets and at what time.
- **This week (all models):** the weekly limit across every model.
- **This week (*model*):** a model's own weekly limit (for example Fable), when your plan has one.
- **Limit: *name*:** any other limit the service reports, by the service's own name.
- **Extra-usage credits:** how much of your monthly credit cap is spent, and whether credits are on.
  When they are on, they pay for use past your plan's limits.
- **Limit resets:** resets your plan has granted (for example for a new model's launch). Each one
  wipes some limits once, when you use it from Claude Code; claudemeter shows how many are left
  and the date to use them by, and marks used ones *Used*. It never uses one itself.
- **API credits:** the API (Console) organisation linked to your account and when it was linked.
- **This week by where you used Claude:** each surface's share of the weekly limit (Claude Code,
  chats, …). Hide it in **Settings › Usage**.
- **Updated *time*** and **Refresh:** when the figures came in, and a button to ask again now.

The gauge and bars are green, turn amber from 75 % and red from 90 % (or sooner when the service flags a limit).
When a refresh fails, the last figures stay, marked with their time, and a red box says why.

---

## The tray

While claudemeter runs, its gauge icon sits in the tray. Hover it for *Session … · Week …*;
click it to open the window. Its menu has **Open claudemeter**, **Refresh now** and **Quit**.
The header's small button at the right hides the window to the tray.

---

## Settings

| Setting | What it does |
|---|---|
| **Refresh every (minutes)** | 1, 5 (default), 15, 30 or 60 minutes between automatic refreshes |
| **Keep the window above other windows** | The window stays on top of other windows |
| **Show where the week's usage went** | Shows or hides the weekly breakdown |
| **Appearance** | System, Light or Dark |
| **Language** | Follow system, English or Español |
| **Keep running in the tray when I close the window** | Closing the window hides it instead of quitting |
| **Start at logon (in the tray)** | Starts claudemeter hidden in the tray when you log on to Windows |
| **Check for updates automatically** | Looks for a new version once a day |

Everything you change, including the window's place and size, is remembered.

---

## Updates

claudemeter looks for a new version on GitHub and GitLab. When one is out, a bar at the top offers
**Update and restart**, **Skip this version** and ×. It downloads the update, checks its
signature and checksum, replaces itself and restarts. **Settings › Updates** shows the version,
the last check and **Check now**. A copy built from source doesn't update itself.

---

## Troubleshooting

| What you see | What to do |
|---|---|
| *Claude Code isn't signed in on this computer* | Install Claude Code, run `claude` and sign in, then press **Refresh** |
| *Claude Code's sign-in has expired* | Open Claude Code and send a message; it renews its sign-in and claudemeter picks it up on its next refresh |
| *The usage service asked to slow down* | Nothing: claudemeter waits longer before the next try. Choose a longer interval if it happens often |
| *The usage service couldn't be reached* | Check your internet connection; claudemeter keeps trying at the chosen interval |
| *…answered in a way this version doesn't understand* | Anthropic changed the service. Check **Settings › Updates** for a new version |
| *Couldn't save the settings* | The settings folder isn't writable; check `%APPDATA%\Breren\claudemeter\config` |
| The window doesn't open when you start it again | It is already running: look for its icon in the tray (it may be in the hidden icons) |

**Collecting a log for a report:** quit claudemeter, start it from a terminal with
`set LOG_LEVEL=debug` then `claudemeter`, reproduce the problem, and attach the newest file from
`%APPDATA%\Breren\claudemeter\data\logs`. The log never holds your sign-in token.

---

## Help

Report a problem as described in [Reporting Bugs](../CONTRIBUTING.md#reporting-bugs), on
[GitHub](https://github.com/Ran-n/claudemeter/issues), [GitLab](https://gitlab.com/Ran-n/claudemeter/-/issues)
or [Codeberg](https://codeberg.org/Ran-n/claudemeter/issues).
