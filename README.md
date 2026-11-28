<h1 align="center">Fastcopy 5 Pro - High-Throughput File Copy Utility for Windows 10/11</h1>

<p align="center"><i>Fastcopy 5 Pro is a Windows 10/11 copy and move engine for users moving multi-terabyte archives, drive images, and virtual machine disks between volumes. This page documents requirements, configuration paths, command-line flags, and resume behavior for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2b8a3e?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Fastcopy 5 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://saad-vu4.github.io/fastcopy-5-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Fastcopy 5 Pro is a Windows file transfer tool that prioritizes sustained throughput and verified delivery over convenience. It runs either as a GUI application or a headless CLI helper suitable for scheduled jobs on storage arrays and workstations alike.

### What It Does

Copies and moves files and directory trees between local drives, USB enclosures, and network shares while computing a per-file verification hash (Fastcopy Verify or MD5) so completed jobs can be cryptographically confirmed. Interrupted jobs resume from checkpoint state stored on the destination volume rather than restarting the tree.

### Who It Is For

Storage administrators, video editors, backup operators, and developers migrating multi-hundred-gigabyte working sets between NVMe, SATA, and external enclosures. It is also used to clone project trees and VM disks where partial writes would be costly to redo.

### What Ships in the Build

The installer registers `Fastcopy5.exe` (GUI), `Fastcopy5CLI.exe` (headless copy engine), and a Windows shell extension that adds `Send to Fastcopy` and drag-and-drop targets. A portable ZIP build is also available that runs without administrator rights.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core x64, 1.8 GHz | 8-core x64 with SSE4.2 |
| RAM | 4 GB | 16 GB or more for parallel queues |
| Display | 1280x720, 100% scaling | 1920x1080, per-monitor DPI aware |
| Storage | 250 MB for install, target volume must support NTFS, ReFS, or exFAT | NVMe or USB 3.2 destination with 10 Gbps or faster link |
| Verification | Hash compute adds 15% to 35% wall-clock time | Dedicated checksum volume or spare CPU cores |

## Key Features

* **Verify-on-copy checksums** , computes a per-file hash during the write pass so mismatches are logged without a second read.
* **Checkpointed resume** , stores byte offsets per file in a sidecar journal so interrupted jobs continue after reboot.
* **Parallel file queues** , runs up to 8 concurrent file streams with per-queue bandwidth limits.
* **Long-path and sparse-file support** , encodes paths beyond 260 characters and preserves NTFS sparse extents.
* **Filter rules** , includes or excludes by wildcard, size range, modified date, and attribute.
* **Shell integration** , exposes context menu actions for copy, move, mirror, and verify-only.
* **Job scheduling hooks** , exports a saved job as a `.fcjob` file that Task Scheduler or `Fastcopy5CLI.exe` can replay.
* **Byte-level logging** , writes per-file start, end, and hash lines to a CSV so failures can be triaged offline.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Fastcopy\config.ini` | Per-user GUI preferences, last-used source/destination, filters |
| `%APPDATA%\Fastcopy\jobs\` | Saved `.fcjob` job definitions and presets |
| `%LOCALAPPDATA%\Fastcopy\logs\` | Default CSV operation logs and error dumps |
| `%LOCALAPPDATA%\Fastcopy\resume\` | Checkpoint journals used by resume-on-restart |
| `%PROGRAMDATA%\Fastcopy\policy.ini` | Machine-wide policy overrides (verification, parallelism) applied to all users |
| `%PROGRAMDATA%\Fastcopy\shell\` | Shell extension registration and context menu allow-list |

| Setting | Default | Notes |
|---|---|---|
| Verification mode | Fastcopy Verify | Options: None, Fastcopy Verify, MD5, SHA-256 |
| Parallel file streams | 4 | Raise to 8 for NVMe-to-NVMe, lower to 1 for spinning disks |
| Buffer size per stream | 64 MB | 256 MB improves throughput on 10 GbE SMB targets |
| On error behavior | Skip and log | Alternatives: Abort job, Retry x3, Halt queue |
| Auto-start with Windows | Disabled | Only starts tray agent, not any job |
| Update channel | Stable | Channel options: Stable, Beta, Off |
| Log level | Standard | Verbose adds per-chunk lines and increases log size |

## Mode Comparison

| Mode | Average throughput (NVMe to NVMe) | Verification cost | Parallelism default | Best for |
|---|---|---|---|---|
| Standard Copy | ~2.1 GB/s | None | 4 streams | Routine file moves where checksums are not required |
| Verify Copy (Fastcopy Verify) | ~1.6 GB/s | ~25% extra | 4 streams | Backups, drive migrations, archival writes |
| Verify Copy (SHA-256) | ~1.2 GB/s | ~65% extra | 4 streams | Compliance and evidence-grade transfers |
| Mirror / Sync | ~1.8 GB/s | Optional | 4 streams | Keeping a working tree identical to a source |
| Move (delete after verify) | ~1.5 GB/s | ~25% extra | 4 streams | Reclaiming space after a verified transfer |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start transfer with current job | `F5` |
| Pause active queue | `F6` |
| Resume paused queue | `F7` |
| Cancel active job (keeps journal) | `Esc` |
| Open job editor | `Ctrl+E` |
| Save current job to `.fcjob` | `Ctrl+S` |
| Open log folder in Explorer | `Ctrl+L` |
| Toggle verify mode for next run | `Ctrl+Shift+V` |
| Show tray agent / hide main window | `Ctrl+Alt+F` |
| Paste source or destination from clipboard | `Ctrl+Shift+Insert` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `/job` | `path\to\file.fcjob` | Runs a saved job definition non-interactively |
| `/src` | `path` | Overrides the source path in the loaded job |
| `/dst` | `path` | Overrides the destination path in the loaded job |
| `/verify` | `fastcopy\|md5\|sha256\|none` | Sets verification algorithm for this run |
| `/parallel` | `1..8` | Sets concurrent file stream count |
| `/resume` | `on\|off` | Enables or disables checkpoint resume for this job |
| `/log` | `path\to\file.csv` | Writes a per-file CSV log to the given path |
| `/quiet` | none | Suppresses tray notifications and progress UI |
| `/retry` | `N` | Retries a failed file N times before applying on-error behavior |

```bash
Fastcopy5CLI.exe /job "%APPDATA%\Fastcopy\jobs\media-archive.fcjob" /verify sha256 /parallel 8 /log "D:\logs\media-archive.csv" /resume on
```

| Exit Code | Meaning |
|---|---|
| 0 | Job completed, all files verified |
| 2 | Completed with skipped files (see CSV log) |
| 3 | Aborted by user or on-error policy |
| 4 | Verification mismatch detected on one or more files |
| 5 | Job could not start (bad job file, missing source, locked destination) |

## Troubleshooting

### Verification mismatch reported on files that open fine
Hashes disagree between source and destination even though the destination file opens and plays. This typically means the source file changed during the copy or a filesystem-level write cache flushed late.

1. Rerun with `/verify sha256` and `/parallel 1` to eliminate concurrency as a factor.
2. Confirm no editor or sync client holds a write handle on the source tree during the run.
3. Check the CSV log at `%LOCALAPPDATA%\Fastcopy\logs\` for the specific files and their recorded start and end times.
4. If only network destinations are affected, disable write caching on the target share or mount point and rerun.

### Resume restarts from the beginning of a file
The checkpoint journal is missing or was invalidated, so the engine re-copies the current file from offset zero.

1. Confirm the `%LOCALAPPDATA%\Fastcopy\resume\` folder is writable and not excluded by antivirus.
2. Verify `/resume on` was passed or enabled in the job definition.
3. Check that the destination filesystem is NTFS, ReFS, or exFAT, since FAT32 does not support resumed writes.
4. If the source volume was remounted mid-run, accept the restart for that file and confirm subsequent files resume correctly.

### Copy stalls at reduced speed on USB or network targets
Throughput drops below link capacity after the first few hundred megabytes, and progress updates slow to a crawl.

1. Reduce `/parallel` to 1 or 2 for single-spindle USB drives and 2 to 4 for SMB shares.
2. Increase buffer size to 256 MB only when the target link is 10 GbE or faster.
3. Disable verification for the first pass, then run a verify-only pass against the completed tree.
4. Check Event Viewer under `System` for disk or network timeouts matching the stall window.

### Shell context menu actions are missing
Right-click on a file or folder does not show Fastcopy 5 Pro entries after an upgrade.

1. Open the installer and choose the Repair option to re-register the shell extension.
2. Confirm `%PROGRAMDATA%\Fastcopy\shell\` exists and contains the allow-list INI file.
3. In Explorer, run `taskkill /f /im explorer.exe` then `start explorer.exe` to reload the shell.
4. If policy blocks shell extensions, launch via `Fastcopy5.exe` directly instead.

## FAQ

### Does Fastcopy 5 Pro modify source files during a move?
No. The move path copies and verifies the destination file first, then deletes the source only after verification succeeds. If verification fails or the job is aborted, the source remains intact.

### Can two jobs write to the same destination folder concurrently?
Yes, provided their source trees do not overlap. The engine locks individual destination files, not the folder, so parallel jobs into the same share are supported. Overlapping trees are detected and the second job is queued.

### How large can a single job be before the journal becomes impractical?
Jobs of several terabytes transfer fine as long as the destination supports the total size. The journal grows per file, not per byte, so millions of small files consume more journal space than a handful of large ISOs.

## Notes

Fastcopy 5 Pro is a commercial product of its respective vendor; Windows, NTFS, ReFS, and exFAT are trademarks of Microsoft Corporation. Feature availability and defaults may differ between build and release channel. Refer to the bundled release notes for the exact version you installed.