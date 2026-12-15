<h1 align="center">Filmora Business - Team Video Editing Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Filmora Business - video editor for teams, shared review workspace, branded project templates</i></p>

<p align="center"><img src="./assets/cover.png" alt="Filmora Business on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Launch the Installer</h2>

<p align="center">
  <a href="https://poojaalvarez.github.io/filmora-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Review Queue panel so editors can see every pending comment and approval request on a project without switching to the browser workspace.
* Fixed an export failure that occurred when a shared project referenced a font missing from the local Windows font library.
* Improved timeline scrubbing responsiveness on projects with more than 40 video tracks and nested sequences.
* Updated the bundled H.265/HEVC encoder to 4.2, reducing proxy file sizes by roughly 15 percent at identical quality settings.
* Removed the legacy Project Archive wizard; archiving now runs through File > Project Management > Consolidate Media.
​
## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.2 | 2026-02-11 | Review Queue panel, HEVC encoder 4.2, font fallback fix |
| 2026.1.3 | 2026-01-19 | Comment notifications, proxy path repair, color tag sorting |
| 2026.1 | 2025-12-03 | Brand kit sync, nested sequence export, team license seat manager |
| 2025.4.2 | 2025-10-27 | Stability fixes, timeline snap accuracy, media relink dialog |
| 2025.4 | 2025-09-15 | Shared media library, role permissions, XML project import |

## Core features

* Shared workspace for editors, reviewers, and managers with per-project role permissions.
* Branded template libraries with locked color, logo, and typography presets pulled from a brand kit.
* Frame-accurate comments and approval states attached to timeline markers and rendered previews.
* Multi-track timeline editor supporting nested sequences, proxy editing, and 4K preview scaling.
* Centralized media library with proxy generation and relink handling for moved drive paths.
* Project consolidation and archive tooling for handing finished timelines to another workstation.
* Export presets for H.264, H.265/HEVC, ProRes, and platform-specific delivery targets.
* Seat management for team licenses, with activation status visible from the workspace admin panel.

## Migration from previous versions

Version 2026.2 replaces the Project Archive wizard with Consolidate Media and moves archive settings from a standalone `.fmbarc` file into the project file itself. Projects created in 2025.4 or earlier open normally, but old `.fmbarc` archives are read-only and must be re-consolidated before they can be edited. Brand kits stored in the legacy `.fmbkit` format are converted automatically on first open.

To upgrade, close Filmora Business and run File > Project Management > Back Up Settings to write a copy of preferences to your Documents folder, then start the 2026.2 installer over the existing installation. After launch, point Preferences > Brand Kits at the converted folder and confirm seat assignments in the workspace admin panel before opening shared projects.

## FAQ

### Do 2025.4 projects open in 2026.2 without conversion?

Yes. Projects save forward to the 2026 format on first save, which means a project opened once in 2026.2 cannot be reopened in 2025.4. Keep a copy of any timeline still in active rotation with older workstations.

### Where do brand kit assets live after the upgrade?

They move from the per-user AppData folder to the shared workspace storage configured by your admin. Locally cached copies remain under Documents\Filmora Business\BrandKits for offline editing.

### Can reviewers approve a video without a paid seat?

Reviewer access is a separate role from editor seats and does not consume a license. Admins assign it per project from the workspace admin panel, and reviewers only see the Review Queue and comment threads.
​
### What happens to comments if a project is consolidated?

Comments and approval states travel with the project file. Consolidation copies referenced media and rewrites paths, so markers and threads stay attached to the correct timeline positions.

## Notes

Filmora and Filmora Business are trademarks of Wondershare Technology. Windows is a trademark of Microsoft Corporation. Feature availability may differ by license tier and workspace configuration.

<!-- m:3b16381c4b -->

