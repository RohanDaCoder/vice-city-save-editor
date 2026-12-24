//! Synthetic save construction for tests and examples.
//!
//! Builds a structurally valid save (all 23 blocks, plausible constants,
//! correct checksum) that exercises every field the editors touch. Real
//! saves are the same shapes with non-zero content.

use crate::save::{Block, SaveFile};

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_f32(out: &mut Vec<u8>, value: f32) {
    push_u32(out, value.to_bits());
}

fn push_str16(out: &mut Vec<u8>, text: &str) {
    for unit in text.encode_utf16().take(23) {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&[0, 0]);
}

/// Builds the raw bytes of a synthetic, valid save file.
#[expect(clippy::too_many_lines, reason = "one builder line per save block")]
pub fn synthetic_bytes() -> Vec<u8> {
    let mut blocks: Vec<Block> = Vec::with_capacity(23);

    // Block 0: simple vars + nested script block.
    let mut data = Vec::new();
    push_str16(&mut data, "Test Save");
    data.resize(0x30, 0);
    for word in [2026u16, 6, 1, 15, 12, 30, 0, 0] {
        data.extend_from_slice(&word.to_le_bytes());
    }
    push_u32(&mut data, 0x31441); // file size marker
    push_u32(&mut data, 0); // level
    push_f32(&mut data, 100.0); // camera
    push_f32(&mut data, 200.0);
    push_f32(&mut data, 10.0);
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
    data.resize(0xE4, 0); // radio positions
    assert_eq!(data.len(), 0xE4);
    // Nested script block: [size][SCR\0][size again][A: 0][B: 0x248]
    let script_b = 0x248usize;
    let script_len = 4 + 4 + 4 + (4 + script_b); // SCR\0 + size + A + B
    push_u32(&mut data, script_len as u32);
    data.extend_from_slice(b"SCR\0");
    push_u32(&mut data, script_len as u32);
    push_u32(&mut data, 0); // subblock A: no globals
    push_u32(&mut data, script_b as u32);
    data.resize(data.len() + script_b, 0);
    blocks.push(Block::from_content(&data));

    // Block 1: player peds.
    let mut data = Vec::new();
    push_u32(&mut data, 0x703); // subblock size
    push_u32(&mut data, 1); // player count
    let mut player = vec![0u8; 0x6FF];
    let put_u32 = |buf: &mut Vec<u8>, at: usize, value: u32| {
        buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    put_u32(&mut player, 0x3E, 400.0f32.to_bits()); // x
    put_u32(&mut player, 0x42, 500.0f32.to_bits()); // y
    put_u32(&mut player, 0x46, 20.5f32.to_bits()); // z
    put_u32(&mut player, 0x35E, 100.0f32.to_bits()); // health
    put_u32(&mut player, 0x362, 50.0f32.to_bits()); // armor
    put_u32(&mut player, 0x412 + 3 * 0x18, 17); // weapon slot 3: Colt .45
    put_u32(&mut player, 0x412 + 3 * 0x18 + 0xC, 100); // ammo
    player[0x50E] = 0; // selected slot
    put_u32(&mut player, 0x60E, 100.0f32.to_bits()); // max stamina
    put_u32(&mut player, 0x6E2, 6); // max wanted
    put_u32(&mut player, 0x6E6, 1800); // max chaos
    player[0x6EA..0x6EA + 6].copy_from_slice(b"player");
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

    // Block 18: player info.
    let mut data = Vec::new();
    push_u32(&mut data, 0x170);
    push_u32(&mut data, 25000); // money
    data.push(0); // wasted/busted state
    data.resize(0x19, 0);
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
    data.resize(0x174, 0);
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
    let bytes = synthetic_bytes();
    SaveFile::from_bytes(&bytes).expect("synthetic save must parse")
}
