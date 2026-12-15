<h1 align="center">Tunecore Desktop - Music Distribution Client for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Tunecore Desktop - music distribution, release scheduling, royalty reporting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tunecore Desktop on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open the Setup Guide</h2>

<p align="center">
  <a href="https://wijaya-stanislav.github.io/tunecore-desktop/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a delivery scheduler that queues release deliveries per store with timezone-aware release dates.
* Fixed royalty reports failing to import when the CSV contained non-ASCII artist names.
* Improved the release editor load time by caching store metadata locally between sessions.
* Removed the legacy XML royalty export format in favor of the current CSV format.
* Updated the streaming store catalog to the Q2 store list, including refreshed territory options.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Delivery scheduler, cached store metadata, CSV royalty import fix |
| 2026.1 | 2026-01-14 | Territory picker rework, faster release upload, store catalog refresh |
| 2025.6 | 2025-11-20 | Royalty report filters, sales chart export, crash on bulk delete fixed |
| 2025.5 | 2025-09-03 | Multi-disc release support, artwork validation, scheduler previews |
| 2025.4 | 2025-07-09 | Store delivery log viewer, settings backup, signed installer |

## Core features

* Create single and multi-track releases with per-track metadata and artwork.
* Schedule store delivery per store, including regional release dates and timezones.
* Track delivery status per store from a single release view with a delivery log.
* Import royalty and sales reports as CSV and reconcile them against releases.
* Filter sales and royalty views by release, store, territory, and date range.
* Export royalty and sales summaries for accounting and tax reporting.
* Validate artwork, audio formats, and ISRC codes before a release is submitted.
* Sign in with Tunecore account credentials and keep session tokens in Windows Credential Manager.

## Migration from previous versions
​
Version 2026.1 and later no longer read the legacy XML royalty export and the old `Documents\Tunecore Desktop\exports\xml` folder is no longer scanned. Release drafts saved under the 2024.x schema are converted on first open, and any draft that fails conversion is moved to `Documents\Tunecore Desktop\quarantine` instead of being deleted. Store metadata caches live under `%LOCALAPPDATA%\Tunecore Desktop\cache` and are rebuilt automatically.

Before upgrading, open Settings and choose Back up settings and releases to write a `.tcdbackup` archive, then close every Tunecore Desktop window. Run the 2026.2 installer over the existing install, then sign in once so the scheduler cache is rebuilt. To restore, use Import backup from the Settings menu and point it at the `.tcdbackup` file.

## FAQ

### How do I move a scheduled release to a different date after it has been queued?

Open the release, select the Scheduled tab, and edit the delivery date per store. Changes made at least 48 hours before the delivery time are applied automatically; later changes require resubmitting that store's delivery.

### Where do royalty CSV exports come from for import?

Tunecore account royalty reports downloaded as CSV from the web dashboard. Each file must include a header row with release ID, store, territory, and amount columns, which the importer maps on first use and remembers afterward.

### Can I keep separate release catalogs for different artist profiles?

Yes. Artist profiles are stored locally and each release is assigned to one profile. Switching profiles in the toolbar filters the release list, the scheduler, and the royalty views without signing out.

### What happens to a release if a store delivery fails partway through?

The failed store is marked in the delivery log with the returned reason and the rest of the stores continue. Retry only the failed store from the release view once the metadata or artwork issue has been corrected.
​
## Notes

Tunecore Desktop is an independent client for working with Tunecore music distribution and reporting. Tunecore is a trademark of its respective owner, and this software is not affiliated with or endorsed by Tunecore.

<!-- m:6f0083c0ef -->

