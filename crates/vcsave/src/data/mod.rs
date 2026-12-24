//! Game data tables: weapons, vehicles, ped models, radio stations.
//!
//! These are facts about the game's data files (weapon.dat, vehicles.ide,
//! peds.ide), not part of any particular save.

mod peds;
mod vehicles;
mod weapons;

pub use peds::{ped_name, PED_MODELS};
pub use vehicles::{vehicle_name, VEHICLES};
pub use weapons::{weapon_name, weapon_slot, WEAPONS};

/// Radio station names by index; 9 and 10 both mean "off" (10 appears in
/// stored-car records).
pub const RADIO_STATIONS: [&str; 11] = [
    "Wave 103",
    "Flash FM",
    "K-Chat",
    "Fever 105",
    "V-Rock",
    "VCPR",
    "Radio Espantoso",
    "Emotion 98.3",
    "Wildstyle",
    "Radio Off",
    "Radio Off (stored car)",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_lookup_works() {
        assert_eq!(weapon_name(0), Some("Fist"));
        assert_eq!(weapon_name(17), Some("Colt .45"));
        assert_eq!(weapon_name(33), Some("Minigun"));
        assert_eq!(weapon_name(35), None);
        assert_eq!(weapon_slot(26), Some(6));
    }

    #[test]
    fn vehicle_lookup_works() {
        assert_eq!(vehicle_name(130), Some("Landstalker"));
        assert_eq!(vehicle_name(236), Some("Cheetah (race)"));
        assert_eq!(vehicle_name(129), None);
        assert_eq!(vehicle_name(237), None);
    }

    #[test]
    fn ped_lookup_works() {
        assert_eq!(ped_name(1), Some("Police Officer"));
        assert_eq!(ped_name(52), Some("Random Guy"));
        assert_eq!(ped_name(161), Some("Tommy Vercetti"));
        assert_eq!(ped_name(188), None);
    }

    #[test]
    fn every_weapon_has_a_slot() {
        for (id, _, slot) in WEAPONS {
            assert!(slot <= &9, "weapon {id} has invalid slot {slot}");
        }
    }
}
