<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.582316
+ Revised: 	2026/12/10 21:19:24.186831
-->

# Changelog

All notable changes to claudemeter are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1] - 2026-12-11

### Changed

- Changed the log to say whether an update replaced the program directly or with administrator rights
- Changed the log line about a kept update leftover to say that a protected folder's old copy goes at the next Windows restart

### Fixed

- Fixed a command-line usage error from the administrator step being taken for a successful update: its "replaced, record not updated" exit code is now 3, not 2

## [0.2.0] - 2026-12-10

### Added

- Added a bar above the gauges for the nearest limit, the one that stops you first, with its share and reset time

### Changed

- Changed the window's title bar into the app's own header, which drags the window and holds the close button
- Changed the gauges' percentages to sit lower, near the middle of the ring
- Changed the window's default and smallest sizes to 560 × 380 and 460 × 340, so the content keeps the title bar's room; a size saved by 0.1.0 opens once at the new default, where the window was

## [0.1.0] - 2026-12-10

### Added

- Added the usage window, wide and low, with tabs for Usage, Credits, Resets and Activity, and Settings behind a gear
- Added the signed-in account on the Usage tab, with the plan's name set large and its usage multiple under it
- Added an arc gauge per limit (the session, the week, each model's week, and any limit the service adds later), side by side and evenly spread, each with a countdown to its reset
- Added the monthly extra-usage credits and the linked API organisation, with its prepaid credit balance and link date, on the Credits tab
- Added the limit resets your plan grants on the Resets tab: how many are left, the date to use them by, and which are used (claudemeter never uses one)
- Added where the week's usage went on the Activity tab, which can be switched off
- Added reading Claude Code's own sign-in, read-only, and asking the usage service `/usage` asks, under Claude Code's client name
- Added refreshing every 1, 5, 15, 30 or 60 minutes (5 by default), waiting longer when the service asks to slow down, and keeping the last figures on screen with the reason when a refresh fails
- Added the tray icon: a tooltip with the session and week, and **Open claudemeter**, **Refresh now** and **Quit**
- Added hiding to the tray, running on in the tray when the window closes, starting at logon, and one running copy at a time
- Added keeping the window above other windows
- Added light, dark and system themes in the app's own palettes, and English and Spanish
- Added the in-app updater: it checks GitHub and GitLab, verifies the signature and checksum before installing, and restarts into the new version
- Added updating a copy in a folder you can't write to, after one administrator prompt; the administrator's step installs only a newer claudemeter signed with its release key
- Added an installing step to the update bar, after which an update can no longer be cancelled; quitting while it runs still restarts into the new version
- Added an update check at once when claudemeter finds settings saved by a newer version
- Added a message when the settings file can't be read at start, which leaves the file untouched instead of saving defaults over it
- Added keeping every damaged settings file under its own dated name, and keeping the other settings when one group holds a value this version can't read
- Added moving the window back onto the main screen when the screen it was saved on is gone
- Added a dialog for problems before the window opens, such as a running copy that doesn't answer
- Added the uninstaller asking you to quit claudemeter first while it runs
- Added daily log files, the last 14 kept, holding no sign-in token, name or e-mail address
- Added Settings with General, Appearance, Updates and About tabs
- Added a portable program and a per-user installer for Windows
