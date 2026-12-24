# Save file format (GTA: Vice City, PC)

This document records the format facts implemented by the `vcsave` crate. It
is the single source of truth for offsets and sizes; keep it in sync with the
code.

Facts were cross-verified against three independent sources:

1. GTAMods Wiki, *Saves (GTA VC)* — community-documented block layout.
2. The BExplorer/ViceCityToolset published structure headers
   (`adslbarxatov/ViceCityToolset`, `src/BExplorerLib/*.h`), tested against
   real save files.
3. The reverse-engineered game source `reVC`
   (`src/save/GenericGameStorage.cpp`, `src/core/Pools.cpp`,
   `src/core/PlayerInfo.cpp`), which contains the game's own save and load
   routines.

Where sources disagreed, the game's own code won.

## File-level layout

- Files are named `GTAVCsfX.b`, X = slot 1..8, stored under
  `GTA Vice City User Files` in the user's Documents folder.
- Standard retail size: **0x31464** bytes (201,828). A few bytes of slack is
  tolerated; the parser walks blocks instead of trusting a fixed size.
- Little endian throughout.
- Structure:

```
[Block 0 size: u32][Block 0 data (align4(size) bytes)]
[Block 1 size: u32][Block 1 data (align4(size) bytes)]
...                                    (23 blocks, index 0..22)
[padding "blocks": size-prefixed zero runs]
[checksum: u32]
```

- The **size dword** of each block holds the *aligned* logical size of the
  data that follows (`align4(logical_size)`), and exactly that many bytes
  follow it. `align4(n) = (n + 3) & !3`.
- After block 22 the game appends zero-filled, size-prefixed padding runs
  until the file reaches its final size, then a single `u32` checksum.
- **Checksum**: an additive `u32` sum of *every* byte of the file before the
  final checksum dword (block size dwords, block data and padding included).
  Overflow wraps naturally.

## Block order

| # | Block | Typical size dword |
| --- | --- | --- |
| 0 | Simple vars + script block (nested) | 0xE4/0xE8 + script |
| 1 | Player peds | 0x708 |
| 2 | Garages | 0x1EC8 |
| 3 | Game logic (taxi shortcuts) | 0x108 |
| 4 | Vehicles | variable |
| 5 | Objects | variable |
| 6 | Paths | variable |
| 7 | Cranes | 0x3EC |
| 8 | Pickups | 0x4498 |
| 9 | Phone info | 0xA34 |
| 10 | Restart points | 0x128 |
| 11 | Radar blips | 0xE1C |
| 12 | Zones | 0x8BE4 |
| 13 | Gangs | 0xE4 |
| 14 | Car generators | 0x1FEC |
| 15 | Particles | variable |
| 16 | Audio script objects | variable |
| 17 | Script paths | variable |
| 18 | Player info | 0x174 |
| 19 | Stats | 0x258 |
| 20 | Set pieces (trigger zones) | 0x1508 |
| 21 | Streaming | 0x130 |
| 22 | Ped types | 0x2EC |

Blocks after index 22 are zero padding and are preserved verbatim.

## Block 0: Simple vars (+ nested script block)

The first 0xE4 bytes (non-Steam) or 0xE8 bytes (Steam version) are the
"simple vars". A Steam save inserts one extra dword at field offset 0x54 and
shifts every later field by 4. Detection is deterministic: the nested script
block starts with `SCR\0` at data offset 0xE8 (non-Steam) or 0xEC (Steam),
because the script block is `[script size: u32]["SCR\0"]...`.

Fields (offsets from block data start, non-Steam; add 4 for Steam after
0x50):

| Offset | Type | Field |
| --- | --- | --- |
| 0x0000 | wchar[24] | Save name (last mission passed, UTF-16LE) |
| 0x0030 | u16 x8 | Save SYSTEMTIME (year, month, dow, day, h, m, s, ms) |
| 0x0040 | u32 | File-size marker (retail: 0x31441) |
| 0x0044 | u32 | Current level / island |
| 0x0048 | f32[3] | Camera position |
| 0x0054 | u32 | ms per game minute (1000 = normal) |
| 0x0058 | u32 | Game clock last-tick timer |
| 0x005C | u8 | Game hour |
| 0x0060 | u8 | Game minute |
| 0x0064 | u32 | Pad number |
| 0x0068 | u32 | Game global timer (ms) |
| 0x006C | f32 | Time scale |
| 0x0070 | f32 | Time step |
| 0x0074 | f32 | Time step (not clipped) |
| 0x0078 | u32 | Frame counter |
| 0x007C | f32 | Time step #2 (1.0) |
| 0x0080 | f32 | Frames per update (1.0) |
| 0x0084 | f32 | Time scale (1.0) |
| 0x0088 | u16 | Old weather type |
| 0x008C | u16 | New weather type |
| 0x0090 | i16 | Forced weather type (-1 if none) |
| 0x0094 | f32 | Weather interpolation |
| 0x0098 | u32 | Weather list offset (0..63) |
| 0x009C | f32 | Vehicle camera view |
| 0x00A0 | f32 | On-foot camera view |
| 0x00A4 | u32 | Current interior |
| 0x00A8 | u8 | Taxi boost jump |
| 0x00AC | u8 | Invert look |
| 0x00B0 | u32 | Extra sky colour |
| 0x00B4 | u32 | Extra colour active flag |
| 0x00B8 | f32 | Extra colour interpolation |
| 0x00BC | u32[10] | Radio station positions |
| 0x00E4 | u32 | Script block size |
| 0x00E8 | ... | Nested script block (`SCR\0` ...) |

## Block 1: Player peds

```
data+0x00  u32  subblock size (0x703)
data+0x04  u32  player count (1)
data+0x08  Player[count], each 0x6FF bytes:
```

Player structure (offsets from player start):

| Offset | Type | Field |
| --- | --- | --- |
| 0x0000 | u32 | Ped type (0 = player) |
| 0x0004 | u16 | Ped model index |
| 0x0006 | u32 | Ped pool index |
| 0x000A | .. | CPlayerPed dump (0x6D8 bytes), see below |
| 0x06E2 | u32 | Max wanted level |
| 0x06E6 | u32 | Max chaos (criminal rating) level |
| 0x06EA | char[21] | Current model name |

CPlayerPed fields used by the editor (offsets relative to the dump start at
player +0xA):

| Offset | Type | Field |
| --- | --- | --- |
| 0x0034 | f32[3] | Position x, y, z |
| 0x0354 | f32 | Health |
| 0x0358 | f32 | Armor |
| 0x0408 + i*0x18 | u32 | Weapon slot i type (weapon ID), i = 0..9 |
| 0x0414 + i*0x18 | u32 | Weapon slot i ammo |
| 0x0504 | u8 | Selected weapon slot |
| 0x0604 | f32 | Max stamina |
| 0x0624 | i32[4] | Auto-target object indices (-1 = none) |

Weapon slot layout: `[type: u32][?: u32][clip size: u32][ammo: u32][?: u64]`
(0x18 bytes per slot).

## Block 18: Player info

```
data+0x00  u32  subblock size (0x170)
```

| Offset | Type | Field |
| --- | --- | --- |
| 0x0004 | i32 | Money |
| 0x0008 | u8 | Wasted/busted state |
| 0x0019 | i32 | Displayed money |
| 0x001D | i32 | Hidden packages collected |
| 0x0021 | i32 | Hidden packages total |
| 0x0025 | u8 | Infinite sprint |
| 0x0026 | u8 | Fast reload |
| 0x0027 | u8 | Fireproof |
| 0x0028 | u8 | Max health (100..200) |
| 0x0029 | u8 | Max armor (0..200) |
| 0x002A | u8 | Busted free (keep money when arrested) |
| 0x002B | u8 | Wasted free (keep weapons when wasted) |
| 0x002C | u8 | Drive-by enabled |

Block data length 0x174 (4 + 0x170, padded).

## Block 19: Stats

```
data+0x00  u32  subblock size (0x253)
```

The stats fields follow in the fixed order implemented by
`crates/vcsave/src/blocks/stats.rs` (see the unit tests for the full list:
kills, explosions, wanted stars, mission counters, R3 mission stats, race
records, budgets, distances, etc.). Block data length 0x258 (4 + 0x253,
padded).

## Block 2: Garages

```
data+0x00  u32  subblock size (0x1EC4)
data+0x04  u32  garage count
data+0x08  u32  free bombs
data+0x0C  u32  free resprays
data+0x10  u32  cars collected (unused)
data+0x14  u32  Securicars collected (unused)
data+0x18  u32  Police cars collected (unused)
data+0x1C  u32  Sunshine Autos garage 1 collection flags
data+0x20  u32  ... garage 2
data+0x24  u32  ... garage 3
data+0x28  u32  ... garage 4
data+0x2C  u32  garage-full message timer
data+0x30  StoredCar[48]  (0x28 bytes each)
data+0x7B0  Garage[32]    (0xA8 bytes each)
data+0x1CB0 tail (0x218 bytes)
```

StoredCar (0x28 bytes): `model u32`, `pos f32[3]`, `rot f32[3]`,
`proofs u32` (bit0 bulletproof, bit1 fireproof, bit2 explosionproof,
bit3 damageproof), `primary u8`, `secondary u8`, `radio u8` (10 = off),
`variation1 u8`, `variation2 u8`, `bomb u8` (0 none, 1 timer, 2 speed,
3 remote, 4 timer-armed, 5 speed-armed), `pad u16`.

## Block 13: Gangs

```
data+0x00  u32  subblock size (0xE0)
data+0x04  "GNG\0"
data+0x08  u32  remaining size (0xD8)
data+0x0C  Gang[9] (0x18 bytes each):
           car model i32 (-1 none), ped model 1 u32, ped model 2 u32,
           ped preference i8 + 3 pad, weapon 1 u32, weapon 2 u32
```

## Other fixed blocks (raw-preserved)

Blocks 3 (taxi shortcuts), 7 (cranes), 8 (pickups), 9 (phones), 10 (restart
points), 11 (radar blips), 12 (zones), 14 (car generators), 15 (particles),
16 (audio), 17 (script paths), 20 (set pieces), 21 (streaming), 22 (ped
types) are kept as raw bytes and round-tripped exactly; editors for the
interesting sub-fields (radar blip positions, restart points) can be added
later following the tables in the sources below.

## Game data tables

Weapon IDs and slot membership (10 slots), vehicle model IDs (130..236) and
ped model IDs are game data and are embedded as tables in
`crates/vcsave/src/data/`.

## References

- GTAMods Wiki, *Saves (GTA VC)*: <https://gtamods.com/wiki/Saves_(GTA_VC)>
- GTAMods Wiki, *List of vehicles (VC)*:
  <https://gtamods.com/wiki/List_of_vehicles_(VC)>
- GTA Connected wiki, VC weapons and ped skins:
  <https://wiki.gtaconnected.com/Resources/GTAVC/Weapons>,
  <https://wiki.gtaconnected.com/Resources/GTAVC/PedSkins>
- ViceCityToolset structure headers:
  <https://github.com/adslbarxatov/ViceCityToolset>
- reVC (reverse-engineered game source):
  `src/save/GenericGameStorage.cpp` et al.
