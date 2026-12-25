# Vice City Save Editor

[![CI](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/ci.yml/badge.svg)](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/ci.yml)
[![Release](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/release.yml/badge.svg)](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/release.yml)
[![Pages](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/pages.yml/badge.svg)](https://github.com/RohanDaCoder/vice-city-save-editor/actions/workflows/pages.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A clean-room, open-source reimplementation of the classic GTA: Vice City
save-game editor, written in Rust. It reads and edits save files from every
classic version of the game — PC retail and Steam (`GTAVCsf*.b`) and the
Android/iOS 10th-anniversary ports (`GTA3sf*.b`) — without data loss:
everything the editor does not touch is preserved byte-for-byte, and the
file checksum is recomputed on save.

There is also a browser version, built from the same core and deployed on
every commit: **[GitHub Pages](https://rohandacoder.github.io/vice-city-save-editor/)**.

This project is not affiliated with Rockstar Games or Take-Two Interactive.
It is a fan tool for single-player saves and must not be used to cheat in
multiplayer or ranked environments.

## Features

- **Lossless editing** — untouched bytes round-trip exactly; only the fields
  you change are rewritten.
- **Four save formats** — PC retail, PC Steam, and the Android/iOS
  10th-anniversary ports are detected automatically and laid out correctly.
- **Checksum aware** — mismatches are reported on load and recomputed on
  save; `vcse fix` repairs corrupt saves.
- **Player** — health, armor, max health/armor, stamina, position, model.
- **Money & packages** — money, displayed money, hidden packages.
- **Weapons** — all ten slots: weapon id plus ammo.
- **Cheat flags** — infinite sprint, fast reload, fireproof, keep
  money/weapons, drive-by, free bombs/resprays, taxi boost.
- **Clock & weather** — game hour/minute, weather ids, time scale.
- **Full statistics editor** — every stats field, editable.
- **Mission checklist** — view and toggle every storyline mission's passed
  flag (PC saves; the mobile ports ship a different script allocation).
- **Update notifications** — both apps compare their version against GitHub
  releases using semantic versioning (never blocking, offline-safe).

## Install

Grab a build for your platform from the
[latest release](https://github.com/RohanDaCoder/vice-city-save-editor/releases/latest):

| File | Platform |
| --- | --- |
| `vcse-v*-x86_64-linux.tar.gz` | Linux (x86_64) |
| `vcse-v*-x86_64-windows.zip` | Windows (x86_64) |
| `vcse-v*-aarch64-macos.tar.gz` | macOS (Apple Silicon) |
| `vcse-v*-x86_64-macos.tar.gz` | macOS (Intel) |

Each archive contains the `vcse` CLI, the `vcse-gui` desktop app and the
license. `SHA256SUMS.txt` lists every archive digest.

## CLI usage

```console
$ vcse info GTAVCsf1.b                 # summary of a save
$ vcse info GTAVCsf1.b --json          # machine-readable output

$ vcse missions GTAVCsf1.b             # the storyline mission checklist
$ vcse missions GTAVCsf1.b --group "Ken Rosenberg"

$ vcse edit GTAVCsf1.b \
    --money 1000000 \
    --displayed-money 1000000 \
    --health 200 --armor 200 \
    --weapon 3=17,500 \                 # slot 3: Colt .45 with 500 rounds
    --mission "Riot=on" \               # mark a mission passed
    --stat peds-killed-in-game=0 \
    --fireproof \
    --output GTAVCsf1-edited.b

$ vcse edit GTAVCsf1.b --money 999999 --force   # overwrite in place
$ vcse fix GTAVCsf1.b --force                    # repair the checksum
$ vcse update                                    # check for a new release
```

Safety rule: `edit` and `fix` never write in place unless you pass
`--force`; use `--output FILE` to write elsewhere.

Run `vcse edit --help` for every editable field (player, money, weapons,
stats, cheat flags, clock and weather).

## GUI usage

Run `vcse-gui`. Type or paste the path to a save file (or drag the file
onto the window), press Enter or Open, edit the fields in the tabs —
player, money, weapons, flags, clock, stats and the mission checklist —
and press Save. The status line reports load/save results and checksum
problems; unsaved changes are marked. The app checks for updates once at
startup and shows a banner when a newer release exists.

## Web usage

Open the [GitHub Pages site](https://rohandacoder.github.io/vice-city-save-editor/),
drop a save file onto the page, edit, and press "Download edited save".
The browser build runs entirely locally; nothing is uploaded. It is rebuilt
and redeployed on every commit to `main`.

Android saves live under
`Android/data/com.rockstargames.gtavc/files` on the device (named
`GTA3sf1.b`..`GTA3sf8.b`); iOS saves are reachable through Finder/iTunes
file sharing.

## Building from source

```console
$ git clone https://github.com/RohanDaCoder/vice-city-save-editor.git
$ cd vice-city-save-editor
$ cargo build --release --locked
```

Binaries land in `target/release/vcse` and `target/release/vcse-gui`.
The workspace needs Rust 1.82 or later; `cargo fmt`, `cargo clippy
--all-targets --all-features -- -D warnings`, `cargo test --workspace` and
`cargo doc --no-deps --workspace` must all pass before pushing (CI enforces
it).

## Project layout

| Crate | Purpose |
| --- | --- |
| `crates/vcsave` | Save-file parser/editor core (no framework dependencies) |
| `crates/vcse-update` | Semver update checks against GitHub Releases |
| `crates/vcse-cli` | Command line interface (clap) |
| `crates/vcse-gui` | Desktop GUI (egui) |
| `crates/vcse-web` | Browser editor (WebAssembly, deployed to GitHub Pages) |

Format knowledge (block layout, field offsets, checksum algorithm) is
documented in [docs/FORMAT.md](docs/FORMAT.md). The static analysis of the
reference binary that led to this reimplementation is recorded in
[docs/ANALYSIS.md](docs/ANALYSIS.md).

## Clean-room statement

The reference Windows executable was analyzed statically only (PE headers,
.NET metadata, resources, call-site tables); it was never executed and no
code, decompiled source or UI assets were copied. The Rust implementation
is an independent expression of the publicly documented Vice City save
format plus the observed feature set. The only reused asset is the
application icon (`assets/icon.ico`), used with the owner's consent.

## License

[MIT](LICENSE) — Copyright (c) 2025 RohanDaCoder.
