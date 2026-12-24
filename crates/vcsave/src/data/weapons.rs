//! Weapon table: (id, name, slot).

/// Every weapon in Vice City: `(id, name, weapon slot)`.
///
/// Slot semantics: 0 hand-to-hand, 1 melee, 2 thrown, 3 handguns,
/// 4 shotguns, 5 submachine guns, 6 rifles, 7 heavy, 8 sniper, 9 special.
pub const WEAPONS: &[(u32, &str, u8)] = &[
    (0, "Fist", 0),
    (1, "Brass Knuckles", 0),
    (2, "Screwdriver", 1),
    (3, "Golf Club", 1),
    (4, "Nitestick", 1),
    (5, "Knife", 1),
    (6, "Baseball Bat", 1),
    (7, "Hammer", 1),
    (8, "Meat Cleaver", 1),
    (9, "Machete", 1),
    (10, "Katana", 1),
    (11, "Chainsaw", 1),
    (12, "Grenade", 2),
    (13, "Remote Grenade", 2),
    (14, "Teargas", 2),
    (15, "Molotov Cocktail", 2),
    (16, "Rocket (unfirable)", 2),
    (17, "Colt .45", 3),
    (18, "Python", 3),
    (19, "Shotgun", 4),
    (20, "Spaz Shotgun", 4),
    (21, "Stubby Shotgun", 4),
    (22, "Tec-9", 5),
    (23, "Uzi", 5),
    (24, "Ingram", 5),
    (25, "MP5", 5),
    (26, "M4", 6),
    (27, "Ruger", 6),
    (28, "Sniper Rifle", 8),
    (29, "Laser Sniper", 8),
    (30, "RPG", 7),
    (31, "Flame Thrower", 7),
    (32, "M60", 7),
    (33, "Minigun", 7),
    (34, "Camera", 9),
    (36, "Detonator", 9),
];

/// Looks up a weapon's display name.
pub fn weapon_name(id: u32) -> Option<&'static str> {
    WEAPONS
        .iter()
        .find(|(weapon_id, _, _)| *weapon_id == id)
        .map(|(_, name, _)| *name)
}

/// Looks up which save slot (0..=9) a weapon belongs to.
pub fn weapon_slot(id: u32) -> Option<u8> {
    WEAPONS
        .iter()
        .find(|(weapon_id, _, _)| *weapon_id == id)
        .map(|(_, _, slot)| *slot)
}
