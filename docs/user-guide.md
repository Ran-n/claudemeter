<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.580906
+ Revised: 	2026/12/10 21:19:24.092258
-->

# claudemeter user guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

This guide explains what claudemeter shows, every setting, and what to do when something goes
wrong. New here? Start with [Getting started](../README.md#getting-started) in the README.

[Before you start](#before-you-start) · [The usage tabs](#the-usage-tabs) · [The tray](#the-tray) · [Settings](#settings) · [Updates](#updates) · [Troubleshooting](#troubleshooting) · [Help](#help)

---

## Before you start

claudemeter reads your usage with Claude Code's sign-in, so Claude Code must be installed and
signed in on the same Windows account. It reads the file Claude Code keeps at
`%USERPROFILE%\.claude\.credentials.json` (or in `%CLAUDE_CONFIG_DIR%` when that is set). It
never changes that file and never renews the sign-in itself; Claude Code does that whenever you
use it. It also reads which Claude Code version you run (from `.claude.json` in `%CLAUDE_CONFIG_DIR%`
when that is set, otherwise `%USERPROFILE%\.claude.json`),
because it asks for your usage under Claude Code's name.

---

## The usage tabs

The window is wide and low. The tabs along the top are **Usage**, **Credits**, **Resets** and
**Activity**; the gear on the right opens Settings.

**Usage** shows:

- **Account:** your name over your e-mail and organisation (left out when it is only the default
  one named after you); on the right, your plan's name (for
  example *Max*) with its multiple under it (*5× usage*).
- **Nearest limit** (with two limits or more): one bar for the limit that stops you first, the
  fullest one, with its share and when it resets. Once it resets, the bar moves on to whichever
  limit is then the fullest.
- **A gauge per limit, side by side and evenly spread, all drawn the same:** the share used inside the
  arc, *used* between its ends, then the limit's name and how long until it resets. A limit not
  started yet says *Starts when used*.
  - **Session:** the rolling five-hour limit.
  - **Week:** the weekly limit across every model.
  - ***Model* week:** a model's own weekly limit (for example *Fable week*), when your plan has one.
  - Any other limit the service reports, by the service's own name.

**Credits** shows, side by side:

- **Extra-usage credits:** how much of your monthly credit cap is spent, and whether credits are on.
  When they are on, they pay for use past your plan's limits.
- **API credits:** the API (Console) organisation linked to your account, its prepaid credit
  balance, and when it was linked. A monthly credit shows in the balance once it has arrived; the
  amount and date of the next one are only on claude.ai.

**Resets** shows:

- **Limit resets:** resets your plan has granted (for example for a new model's launch). Each one
  wipes some limits once, when you use it from Claude Code; claudemeter shows how many are left
  and the date to use them by, and marks used ones *Used*. It never uses one itself.

**Activity** shows **This week by where you used Claude:** each surface's share of the weekly
limit (Claude Code, chats, …). Turning it off in **Settings › General** hides the tab too.

Under every usage tab, **Updated *time*** and **Refresh now** say when the figures came in and ask
again now. A tab with nothing to show says so.

The gauge and bars are green, turn amber from 75 % and red from 90 % (or sooner when the service flags a limit).
When a refresh fails, the last figures stay, marked with their time, and a red box says why.

---

## The tray

While claudemeter runs, its gauge icon sits in the tray. Hover it for *Session … · Week …*;
click it to open the window. Its menu has **Open claudemeter**, **Refresh now** and **Quit**.
The header is also the window's title bar: drag its empty stretch (between the tabs and the icons)
to move the window. Its icons at the right are Settings, hide to the tray, and the **X**, which
closes the window (it stays running in the tray when **Settings › General** says so). There is no
minimise or maximise button: double-click the header's empty stretch to maximise or restore, and
minimise from the taskbar button. **Alt+F4** closes from the keyboard.

---

## Settings

Settings has its own tabs: **General** (usage and system), **Appearance** (theme and language),
**Updates**, and **About**, which also says which service claudemeter reads.

| Setting | What it does |
|---|---|
| **Refresh every (minutes)** | 1, 5 (default), 15, 30 or 60 minutes between automatic refreshes |
| **Keep the window above other windows** | The window stays on top of other windows |
| **Show where the week's usage went** | Shows or hides the weekly breakdown |
| **Appearance** | System, Light or Dark |
| **Language** | System, English or Español |
| **Keep running in the tray when I close the window** | Closing the window hides it instead of quitting |
| **Start at logon (in the tray)** | Starts claudemeter hidden in the tray when you log on to Windows |
| **Check for updates automatically** | Looks for a new version a minute after claudemeter starts (also when it starts in the tray), then once a day; after a failed check, an hour later |

Everything you change, including the window's place and size, is remembered.

---

## Updates

claudemeter looks for a new version on GitHub and GitLab. When one is out, a bar at the top offers
**Update and restart**, **Skip this version** and ×. It downloads the update, checks its
signature and checksum, replaces itself and restarts. If claudemeter sits in a folder you can't
write to (for example a copy someone put in `C:\Program Files`), Windows asks for an
administrator's permission once for that update; saying no leaves the old version in place (where
Windows is set to approve administrators without asking, no prompt shows; the log says
*replacing the program with administrator rights*). The old copy, renamed
`claudemeter.exe.old`, stays beside the program until Windows next restarts, then Windows deletes it. If
claudemeter finds settings saved by a newer version of itself, it looks for an update at once.
**Settings › Updates** shows the version,
the last check and **Check now**. A copy built from source doesn't update itself.

---

## Troubleshooting

| What you see | What to do |
|---|---|
| *Claude Code isn't signed in on this computer* | Install Claude Code, run `claude` and sign in, then press **Refresh now** |
| *claudemeter couldn't read Claude Code's sign-in file* | The file exists but can't be read or makes no sense: run `claude` and sign in again |
| *Claude Code's sign-in has expired* | Open Claude Code and send a message; it renews its sign-in and claudemeter picks it up on its next refresh |
| *Claude Code's sign-in isn't allowed to read usage* | The sign-in lacks that permission (a token made for running Claude Code elsewhere doesn't have it): run `/login` in Claude Code |
| *The usage service asked to slow down* | Nothing: claudemeter waits longer before the next try, and **Refresh now** stays greyed out until then (from the tray it opens the window, which says so). Choose a longer interval if it happens often |
| *The usage service couldn't be reached* | Check your internet connection; claudemeter keeps trying at the chosen interval |
| *…answered in a way this version doesn't understand* | Anthropic changed the service. Check **Settings › Updates** for a new version |
| *Couldn't save the settings* | The settings folder isn't writable; check `%APPDATA%\Breren\claudemeter\config` |
| *The settings file was damaged* | The defaults are in use; the old file is kept beside it as `settings.json.damaged-<date>-<time>` |
| *The settings file couldn't be read* | Another program (often a backup or antivirus tool) held it at start. claudemeter leaves it alone and saves nothing until it restarts: quit and start it again |
| *claudemeter is already running, but didn't answer* | Quit the running copy from its tray icon, or end it in Task Manager, then start it again |
| *claudemeter couldn't open its log file* | Your user folder may be full or read-only; claudemeter works, but keeps no log until that's fixed |
| *claudemeter couldn't start* (a dialog) | The log in `%APPDATA%\Breren\claudemeter\data\logs` says why; attach it to a report |
| The uninstaller says claudemeter is running | Quit it from its tray icon (**Quit**), then click OK |
| The window doesn't open when you start it again | It is already running: look for its icon in the tray (it may be in the hidden icons) |

**Collecting a log for a report:** quit claudemeter, then start it from PowerShell with
`$env:LOG_LEVEL='debug'; & "$env:LOCALAPPDATA\Programs\claudemeter\claudemeter.exe"` (a portable
copy: its own path instead), reproduce the problem, and attach the newest file from
`%APPDATA%\Breren\claudemeter\data\logs` (one file a day; the last 14 are kept). The log never
holds your sign-in token, your name or your e-mail address.

---

## Help

Report a problem as described in [Reporting Bugs](../CONTRIBUTING.md#reporting-bugs), on
[GitHub](https://github.com/Ran-n/claudemeter/issues), [GitLab](https://gitlab.com/Ran-n/claudemeter/-/issues)
or [Codeberg](https://codeberg.org/Ran-n/claudemeter/issues).
