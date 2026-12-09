<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.582316
+ Revised: 	2026/12/09 18:03:36.439915
-->

# Changelog

All notable changes to claudemeter are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- The usage window: the signed-in account and plan, a bar per limit (current session, the week
  across all models, each model's weekly limit, and any limit the service adds later) with a
  countdown to its reset, the monthly extra-usage credits, and where the week's usage went. The
  current session leads as an arc gauge like the app icon's, its share centred in the arc and
  "used" between the arc's ends; the rest sit in soft panels, in the
  app's own light and dark palettes.
- The limit resets your plan grants: how many are left, the date to use them by, and which are
  used. Read-only: claudemeter never uses one.
- The API organisation linked to your account and when it was linked.
- Reads Claude Code's own sign-in, read-only, and asks the same usage service as `/usage`, under
  Claude Code's client name;
  refreshes every 1 to 60 minutes (5 by default), waits longer when the service asks to slow
  down, and keeps the last figures on screen with what went wrong when a refresh fails.
- The tray: a tooltip with the session and week, **Open**, **Refresh now** and **Quit**; hide to
  the tray, keep running in the tray when the window closes, start at logon, one copy at a time.
- Keep the window above other windows.
- Light, dark and system themes; English and Spanish.
- The in-app updater: checks GitHub and GitLab, verifies the signature and checksum before
  installing, and restarts into the new version.
- Settings › About, and a portable program and a per-user installer for Windows.
