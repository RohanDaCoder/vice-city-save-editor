# Reverse-engineering analysis of the reference tool

This document records the static analysis of the reference Windows executable
(`GTA Vice City Save Editor.exe`, SHA-256
`ed9e3a0c3280e92ad82011a9700e732f37a80d6a33b42266adbd3c97816505e0`) that this
project re-implements as a clean-room Rust program. It documents *behavior and
facts only*; no code was copied from the binary. The implementation in this
repository is written from the public save-format documentation listed in
`FORMAT.md` and from the observations below.

## Identity

| Property | Value |
| --- | --- |
| Product name | GTA Vice City Save Editor |
| Version | 3.2.0.0 |
| Company / author | XB36Hazard (xb36hazard.com) |
| Copyright | "Copyright XB36Hazard 2025" |
| Binary | PE32 executable, i386, 3 sections, .NET (CIL), IL-only, 32-bit preferred |
| Runtime | .NET Framework 4.x metadata (v4.0.30319 tables), VB.NET origin |
| Size | 11,616,256 bytes |
| Original language | VB.NET (`Microsoft.VisualBasic` references, `GTAVC_SE.My.MySettings`) |

## Static findings (REA tooling + PE inspection)

- **Obfuscation**: 285 of 286 application types carry machine-generated names
  from an obfuscator's dictionary (`BookmarkCollection`, `AddinStack`,
  `StubHelper`, plus a hallmark misspelling `Pciture`). Only
  `GTAVC_SE.My.MySettings` (the VB.NET settings class) keeps its real name.
  2,328 methods, 1,621 fields, 665 properties.
- **String protection**: the `#US` user-string heap is nearly empty (a few
  dozen strings). Operational strings are encrypted at runtime: the binary
  references `SymmetricAlgorithm` with CBC mode and ISO 10126 padding, and
  contains an `_Encrypted$` marker plus base64 fragments that decode to
  `GTA Vice City Save Editor$` / `GTA Vice City Save Editor*` (key material
  derived from the product name).
- **UI toolkit**: `DevComponents.DotNetBar` (docking/ribbon WinForms
  controls; hundreds of `eCornerType`/`eDotNetBarStyle` call sites), standard
  `System.Windows.Forms`.
- **Resources**: 6 embedded .NET manifest resources totalling ~10.4 MB; five
  are obfuscator-encrypted streams sharing an identical AES-CBC prefix; the
  largest (7.9 MB) is the WinForms resource blob (UI imagery). The PE icon
  group (4 icons, 16..48 px) and the separately supplied `icon.ico` asset are
  unencrypted; this project reuses only the icon asset.
- **Settings**: exactly one user setting, `AutoSaveSettings`, i.e. the tool
  remembers whether to auto-save settings; it stores state under
  `Environment.SpecialFolder.CommonApplicationData` with hidden file
  attributes.
- **Behavioral footprint** (from call-site evidence): `FileStream`
  open/read/write on a user-chosen `.b` file, `String.Equals` and
  `StringComparison` checks on save headers, and symmetric decryption of its
  own resource streams at startup.

## Functional model (what the tool does)

Synthesizing the above with the publicly documented feature set of the
XB36Hazard Vice City editor series, the tool's job is:

1. Open a `GTAVCsf*.b` PC save file (any of the 8 slots), verify integrity.
2. Present a tabbed, dockable UI (DevComponents) covering:
   - player position, health, armor, max health/armor, stamina,
   - money and displayed money, hidden packages,
   - the 10 weapon slots (weapon type + ammo),
   - player model / skin, max wanted level,
   - cheat-style flags (infinite sprint, fast reload, fireproof,
     keep-money/weapons on waste/bust, drive-by),
   - garage contents (stored cars: model, colours, proof flags, bomb type),
   - gang data (cars, skins, weapons),
   - full statistics editor, game clock and weather.
3. Write the modified save back, recomputing the file checksum, while
   leaving untouched blocks byte-identical.
4. Check the vendor site for updates (the binary embeds
   `https://xb36hazard.com`).

Each of those capabilities maps onto documented, public save-format facts
(see `FORMAT.md`); none of them required copying protected expression from
the binary.

## Clean-room statement

- The analysis used only static inspection (metadata, resources, PE headers,
  call-site tables). The binary was never executed.
- No decompiled source, no embedded UI assets and no encrypted resources from
  the reference binary were copied into this project.
- The Rust implementation is an independent expression of the publicly
  documented GTA: Vice City save-file format plus the functional model
  above. The only reused asset is the application icon supplied alongside
  the binary (`assets/icon.ico`), used with the owner's consent.

## Addendum: mobile save formats (Android / iOS)

The 2011-2012 "10th anniversary" ports (`com.rockstargames.gtavc`) keep the
PC block framing, checksum and total size (201,828 bytes) but change two
structures. These facts were established by static analysis of real saves
from both platforms (the GTASaveData test corpus) plus byte-diffing against
PC saves at the same story point, and are validated by this project's
round-trip tests:

- **Simple vars (block 0)**: 0xE0 bytes. A save-version dword (value 5)
  and a 28-unit UTF-16 name field replace the PC timestamp; there is no
  stored timestamp at all. All shared fields from the file-size marker
  onward sit four bytes earlier than PC retail. Mobile saves store the raw
  GXT key (`FIN_1`) rather than the resolved mission name.
- **Player peds (block 1)**: the `CPlayerPed` dump grows by 0x58 bytes (26
  targetable-object slots instead of 4). Android keeps the PC field
  offsets; iOS moves the fields from `CreatedBy` through the weapon slots
  eight bytes earlier. The record footer gains 4 pad bytes after the
  22-byte model name. Record sizes: PC 0x6FF, Android 0x75C, iOS 0x754
  (visible in the block's subblock-size dword as 0x703 / 0x75E / 0x756).
- **Script block**: identical framing, but the mobile `main.scm` has a
  larger variable area (varSpace 36072 vs the PC retail 34336).
- **Everything else** — blocks 2..22, garages, gangs, stats, weapon slot
  records, checksum — matches the PC layout byte-for-byte.
- File names are `GTA3sf1.b`..`GTA3sf8.b` on both mobile platforms.

## Addendum: mission-passed global slots

The mission checklist reads `main.scm` global variables from the nested
script block. The retail slot table in `crates/vcsave/src/missions.rs` was
derived as follows:

1. The reconstructed original script sources (Sergeanur's
   UndefinifiedMiami, the PC 1.00 `main.sc` that recompiles to the shipped
   `main.scm` with Rockstar's own miss2 compiler) declare every global in
   slot order; counting the declarations from `$2` yields each flag's slot.
   `DECLARE_MISSION_FLAG` reuses an already-declared variable and allocates
   nothing.
2. Two anchors were verified against byte-audited real saves
   (liddack/gtavc-save-web-editor's Cone Crazy investigation): `$351` =
   `flag_carpark1_passed` and `$352` = `record_carpark1`. The count matched
   both exactly, validating the whole allocation.
3. The strand-to-mission-name mapping was confirmed from the mission
   scripts themselves: each `*.sc` ends with `REGISTER_MISSION_PASSED
   <GXT key>`, and the game's `american.gxt` maps the keys to the display
   names (e.g. serg2 = TEX_2 = "Two Bit Hit", serg3 = TEX_3 =
   "Demolition Man" — note the order differs from the mission-file names).
4. Full-save validation: a real post-finale retail save reads 62/68
   missions passed with every flag value 0 or 1, and a fresh save reads
   3/68; editing one flag changes exactly that byte plus the checksum.

The mobile ports' script reallocates the globals (a uniform +303 slot shift
matches ~89% of flags but not all, and Android/iOS saves differ from each
other beyond the ped layout), so the mission checklist is PC-only until the
mobile `main.scm` can be mapped with the same rigor.

## Addendum: player-info offsets correction

Block 18's field offsets in early versions of this project were taken from
secondary documentation and were wrong from the displayed money onward
(real saves put it at 0x13, not 0x19; the cheat flags start at 0x1F, not
0x25). The corrected order follows `CPlayerInfo::SavePlayerInfo` field by
field with natural sizes, and was byte-verified against real saves
(packages 100/100, max health/armor 200 on a 100% save). The synthetic
test-save builder was updated to the same layout, so the two can no longer
drift apart silently.
