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
