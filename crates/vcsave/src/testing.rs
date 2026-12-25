//! Synthetic save construction for tests and examples.
//!
//! Builds structurally valid saves (all 23 blocks, plausible constants,
//! correct checksum) that exercise every field the editors touch. Real
//! saves are the same shapes with non-zero content. Variants exist for all
//! four supported platforms; see [`Platform`].

use crate::platform::Platform;
use crate::save::{Block, SaveFile};

/// Script variable area size (bytes) used by the synthetic script block,
/// matching the real per-platform `main.scm` variable space.
fn var_space(platform: Platform) -> usize {
    if platform.is_mobile() {
        36072
    } else {
        34336
    }
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_f32(out: &mut Vec<u8>, value: f32) {
    push_u32(out, value.to_bits());
}

fn push_str16(out: &mut Vec<u8>, text: &str, max_chars: usize) {
    for unit in text.encode_utf16().take(max_chars) {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&[0, 0]);
}

/// Offsets of the player-record fields that the synthetic save fills in,
/// per platform. All platforms share the record header (type, model,
/// handle: 0xA bytes) and the weapon slot stride; mobile ports grow the
/// `CPlayerPed` dump and shift the iOS fields eight bytes earlier.
struct PedLayout {
    position: usize,
    health: usize,
    armor: usize,
    weapon0: usize,
    selected: usize,
    stamina: usize,
    max_wanted: usize,
    max_chaos: usize,
    model_name: usize,
    record_size: usize,
    /// Dword stored in the block's subblock-size field.
    sub_size: u32,
}

const PC_PED: PedLayout = PedLayout {
    position: 0x3E,
    health: 0x35E,
    armor: 0x362,
    weapon0: 0x412,
    selected: 0x50E,
    stamina: 0x60E,
    max_wanted: 0x6E2,
    max_chaos: 0x6E6,
    model_name: 0x6EA,
    record_size: 0x6FF,
    sub_size: 0x703,
};

const ANDROID_PED: PedLayout = PedLayout {
    position: 0x3E,
    health: 0x35E,
    armor: 0x362,
    weapon0: 0x412,
    selected: 0x50E,
    stamina: 0x60E,
    max_wanted: 0x73A,
    max_chaos: 0x73E,
    model_name: 0x742,
    record_size: 0x75C,
    sub_size: 0x75E,
};

const IOS_PED: PedLayout = PedLayout {
    position: 0x3E,
    health: 0x356,
    armor: 0x35A,
    weapon0: 0x40A,
    selected: 0x506,
    stamina: 0x606,
    max_wanted: 0x732,
    max_chaos: 0x736,
    model_name: 0x73A,
    record_size: 0x754,
    sub_size: 0x756,
};

fn ped_layout(platform: Platform) -> &'static PedLayout {
    match platform {
        Platform::Android => &ANDROID_PED,
        Platform::Ios => &IOS_PED,
        Platform::PcRetail | Platform::PcSteam => &PC_PED,
    }
}

/// Builds the raw bytes of a synthetic, valid save file for the given
/// platform. All checksums are valid and every editor-touched field holds a
/// recognizable value.
#[expect(clippy::too_many_lines, reason = "one builder line per save block")]
pub fn synthetic_bytes_for(platform: Platform) -> Vec<u8> {
    let mut blocks: Vec<Block> = Vec::with_capacity(23);
    let vars = var_space(platform);

    // Block 0: simple vars + nested script block.
    let mut data = Vec::new();
    if platform.is_mobile() {
        push_u32(&mut data, 5); // mobile save version number
        push_str16(&mut data, "FIN_1", 27); // 28-unit name field
        data.resize(4 + 56, 0);
    } else {
        push_str16(&mut data, "Test Save", 23); // 24-unit name field
        data.resize(0x30, 0);
        for word in [2026u16, 6, 1, 15, 12, 30, 0, 0] {
            data.extend_from_slice(&word.to_le_bytes());
        }
    }
    push_u32(&mut data, 0x31441); // file size marker
    push_u32(&mut data, 0); // level
    push_f32(&mut data, 100.0); // camera
    push_f32(&mut data, 200.0);
    push_f32(&mut data, 10.0);
    if matches!(platform, Platform::PcSteam) {
        push_u32(&mut data, 0x3DF5_C2FD); // Steam magic dword
    }
    push_u32(&mut data, 1000); // ms per game minute
    push_u32(&mut data, 0); // last clock tick
    data.push(12); // hour
    data.extend_from_slice(&[0, 0, 0]);
    data.push(30); // minute
    data.extend_from_slice(&[0, 0, 0]);
    push_u32(&mut data, 0); // pad number
    push_u32(&mut data, 0); // global timer
    push_f32(&mut data, 1.0); // time scale
    push_f32(&mut data, 0.0166);
    push_f32(&mut data, 0.0166);
    push_u32(&mut data, 0); // frames
    push_f32(&mut data, 1.0);
    push_f32(&mut data, 1.0);
    push_f32(&mut data, 1.0);
    push_u32(&mut data, 1); // old weather
    push_u32(&mut data, 2); // new weather
    push_u32(&mut data, 0xFFFF_FFFF); // forced weather = -1
    push_f32(&mut data, 0.0); // interpolation
    push_u32(&mut data, 0); // weather list offset
    push_f32(&mut data, 0.0); // car camera
    push_f32(&mut data, 0.0); // on-foot camera
    push_u32(&mut data, 0); // interior
    data.push(0); // taxi boost
    data.extend_from_slice(&[0, 0, 0]);
    data.push(0); // invert look
    data.extend_from_slice(&[0, 0, 0]);
    push_u32(&mut data, 0); // extra colour
    push_u32(&mut data, 0); // extra colour on
    push_f32(&mut data, 0.0);
    data.resize(0xBC, 0);
    data.resize(platform.simple_vars_len(), 0); // radio positions
    assert_eq!(data.len(), platform.simple_vars_len());
    // Nested script block: [size]["SCR\0"][size][varSpace][ScriptSpace
    // variables][script data]. Two mission flags are set for the mission
    // view: $220 (intro passed) and $224 (The Party passed).
    let script_b = 0x248usize;
    let script_len = 4 + 4 + 4 + vars + (4 + script_b);
    push_u32(&mut data, script_len as u32);
    data.extend_from_slice(b"SCR\0");
    push_u32(&mut data, script_len as u32);
    push_u32(&mut data, vars as u32);
    let globals_start = data.len();
    data.resize(globals_start + vars, 0);
    let put_global = |data: &mut Vec<u8>, slot: usize, value: u32| {
        let at = globals_start + 4 * slot;
        data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    put_global(&mut data, 220, 1); // flag_intro_passed
    put_global(&mut data, 224, 1); // flag_lawyer_mission1_passed
    push_u32(&mut data, script_b as u32);
    data.resize(data.len() + script_b, 0);
    blocks.push(Block::from_content(&data));

    // Block 1: player peds.
    let layout = ped_layout(platform);
    let mut data = Vec::new();
    push_u32(&mut data, layout.sub_size);
    push_u32(&mut data, 1); // player count
    let mut player = vec![0u8; layout.record_size];
    let put_u32 = |buf: &mut Vec<u8>, at: usize, value: u32| {
        buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    put_u32(&mut player, layout.position, 400.0f32.to_bits());
    put_u32(&mut player, layout.position + 4, 500.0f32.to_bits());
    put_u32(&mut player, layout.position + 8, 20.5f32.to_bits());
    put_u32(&mut player, layout.health, 100.0f32.to_bits());
    put_u32(&mut player, layout.armor, 50.0f32.to_bits());
    put_u32(&mut player, layout.weapon0 + 3 * 0x18, 17); // slot 3: Colt .45
    put_u32(&mut player, layout.weapon0 + 3 * 0x18 + 0xC, 100); // ammo
    player[layout.selected] = 0;
    put_u32(&mut player, layout.stamina, 100.0f32.to_bits());
    put_u32(&mut player, layout.max_wanted, 6);
    put_u32(&mut player, layout.max_chaos, 1800);
    let name = layout.model_name;
    player[name..name + 6].copy_from_slice(b"player");
    data.extend_from_slice(&player);
    blocks.push(Block::from_content(&data));

    // Block 2: garages.
    let mut data = Vec::new();
    push_u32(&mut data, 0x1EC4); // subblock size
    push_u32(&mut data, 0); // garage count
    push_u32(&mut data, 1); // free bombs
    push_u32(&mut data, 0); // free resprays
    data.resize(0x30, 0);
    let mut car = vec![0u8; 0x28];
    put_u32(&mut car, 0, 145); // Cheetah in slot 0
    car[32] = 1; // primary colour
    car[33] = 2; // secondary colour
    car[34] = 10; // radio off
    data.extend_from_slice(&car);
    data.resize(0x30 + 48 * 0x28, 0); // remaining stored cars
    data.resize(0x30 + 48 * 0x28 + 32 * 0xA8, 0); // garage structs
    data.resize(0x1EC8, 0); // tail
    assert_eq!(data.len(), 0x1EC8);
    blocks.push(Block::from_content(&data));

    // Block 3: game logic (taxi shortcuts).
    let mut data = Vec::new();
    push_u32(&mut data, 0x104);
    push_u32(&mut data, 0);
    data.resize(0x108, 0);
    blocks.push(Block::from_content(&data));

    // Block 4: vehicles.
    let mut data = Vec::new();
    push_u32(&mut data, 12);
    push_u32(&mut data, 0);
    push_u32(&mut data, 0);
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 5: objects.
    let mut data = Vec::new();
    push_u32(&mut data, 4);
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 6: paths.
    let mut data = Vec::new();
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 7: cranes.
    let mut data = Vec::new();
    push_u32(&mut data, 0x3E8);
    push_u32(&mut data, 0);
    push_u32(&mut data, 0);
    data.resize(0x3EC, 0);
    blocks.push(Block::from_content(&data));

    // Block 8: pickups.
    let mut data = Vec::new();
    push_u32(&mut data, 0x4494);
    data.resize(0x4498, 0);
    blocks.push(Block::from_content(&data));

    // Block 9: phone info.
    let mut data = Vec::new();
    push_u32(&mut data, 0xA30);
    push_u32(&mut data, 0);
    push_u32(&mut data, 0);
    data.resize(0xA34, 0);
    blocks.push(Block::from_content(&data));

    // Block 10: restart points.
    let mut data = Vec::new();
    push_u32(&mut data, 0x124);
    data.extend_from_slice(b"RST\0");
    push_u32(&mut data, 0x11C);
    data.resize(0x128, 0);
    blocks.push(Block::from_content(&data));

    // Block 11: radar blips.
    let mut data = Vec::new();
    push_u32(&mut data, 0xE18);
    data.extend_from_slice(b"RDR\0");
    push_u32(&mut data, 0xE10);
    data.resize(0xE1C, 0);
    blocks.push(Block::from_content(&data));

    // Block 12: zones.
    let mut data = Vec::new();
    push_u32(&mut data, 0x8BE0);
    data.extend_from_slice(b"ZNS\0");
    push_u32(&mut data, 0x8BD8);
    push_u32(&mut data, 1); // current level
    data.resize(0x8BE4, 0);
    blocks.push(Block::from_content(&data));

    // Block 13: gangs.
    let mut data = Vec::new();
    push_u32(&mut data, 0xE0);
    data.extend_from_slice(b"GNG\0");
    push_u32(&mut data, 0xD8);
    for _ in 0..9 {
        push_u32(&mut data, 0xFFFF_FFFF); // no gang car
        push_u32(&mut data, 0);
        push_u32(&mut data, 0);
        data.push(0xFF); // preference -1
        data.extend_from_slice(&[0, 0, 0]);
        push_u32(&mut data, 0);
        push_u32(&mut data, 0);
    }
    assert_eq!(data.len(), 0xE4);
    blocks.push(Block::from_content(&data));

    // Block 14: car generators.
    let mut data = Vec::new();
    push_u32(&mut data, 0x1FE8);
    data.extend_from_slice(b"CGN\0");
    data.resize(0x1FEC, 0);
    blocks.push(Block::from_content(&data));

    // Block 15: particles.
    let mut data = Vec::new();
    push_u32(&mut data, 4);
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 16: audio script objects.
    let mut data = Vec::new();
    push_u32(&mut data, 12);
    data.extend_from_slice(b"AUD\0");
    push_u32(&mut data, 0);
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 17: script paths.
    let mut data = Vec::new();
    push_u32(&mut data, 0);
    blocks.push(Block::from_content(&data));

    // Block 18: player info (field order byte-verified against real saves).
    let mut data = Vec::new();
    push_u32(&mut data, 0x170); // size dword (sizeof(CPlayerInfo))
    push_u32(&mut data, 25000); // money
    data.push(0); // wasted/busted state
    push_u32(&mut data, 0); // wasted/busted timer
    data.extend_from_slice(&[9, 0]); // traffic multiplier (i16)
    push_f32(&mut data, 1.0); // road density
    push_u32(&mut data, 25000); // displayed money
    push_u32(&mut data, 10); // packages collected
    push_u32(&mut data, 100); // packages total
    data.push(0); // infinite sprint
    data.push(0); // fast reload
    data.push(0); // fireproof
    data.push(100); // max health
    data.push(100); // max armor
    data.push(0); // busted free
    data.push(0); // wasted free
    data.push(1); // drive-by enabled
    data.resize(0x174, 0); // player name (empty) + struct tail
    assert_eq!(data.len(), 0x174);
    blocks.push(Block::from_content(&data));

    // Block 19: stats.
    let mut data = Vec::new();
    push_u32(&mut data, 0x253);
    data.resize(0x258, 0);
    put_u32(&mut data, 4, 42); // total people wasted
    put_u32(&mut data, 124, 0.0125f32.to_bits()); // progress made
    put_u32(&mut data, 128, 0.2f32.to_bits()); // total progress
    put_u32(&mut data, 312, 2500.0f32.to_bits()); // weapon budget
    blocks.push(Block::from_content(&data));

    // Block 20: set pieces.
    let mut data = Vec::new();
    push_u32(&mut data, 0x1504);
    push_u32(&mut data, 0);
    data.resize(0x1508, 0);
    blocks.push(Block::from_content(&data));

    // Block 21: streaming.
    let mut data = Vec::new();
    push_u32(&mut data, 0x12C);
    data.resize(0x130, 0);
    blocks.push(Block::from_content(&data));

    // Block 22: ped types.
    let mut data = Vec::new();
    push_u32(&mut data, 0x2E8);
    data.extend_from_slice(b"PTP\0");
    push_u32(&mut data, 0x2E0);
    data.resize(0x2EC, 0);
    blocks.push(Block::from_content(&data));

    let mut file = Vec::new();
    for block in &blocks {
        file.extend_from_slice(&block.size.to_le_bytes());
        file.extend_from_slice(&block.data);
    }
    let sum = crate::checksum::checksum(&file);
    file.extend_from_slice(&sum.to_le_bytes());
    file
}

/// Returns a parsed synthetic save file. All checksums are valid.
pub fn synthetic_save() -> SaveFile {
    synthetic_save_for(Platform::PcRetail)
}

/// Returns a parsed synthetic save file for the given platform.
pub fn synthetic_save_for(platform: Platform) -> SaveFile {
    let bytes = synthetic_bytes_for(platform);
    SaveFile::from_bytes(&bytes).expect("synthetic save must parse")
}

/// Builds the raw bytes of a synthetic, valid PC retail save file.
pub fn synthetic_bytes() -> Vec<u8> {
    synthetic_bytes_for(Platform::PcRetail)
}
