//! Block 19: statistics — a data-driven field table.
//!
//! The stats block is one long run of `u32`/`f32` counters in a fixed
//! order. Instead of one getter per field, the crate exposes the static
//! [`STATS_FIELDS`] table and [`SaveFile::stat`] / [`SaveFile::set_stat`]
//! accessors by name, plus a few convenience getters for the famous ones.

use crate::blocks::index::STATS;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// The value type of a stats field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatValue {
    /// Unsigned counter.
    U32(u32),
    /// Signed counter.
    I32(i32),
    /// Floating-point amount (budgets, distances, ratings).
    F32(f32),
}

impl StatValue {
    /// Formats the value without a trailing `.0` for integer kinds.
    pub fn display(&self) -> String {
        match *self {
            StatValue::U32(v) => v.to_string(),
            StatValue::I32(v) => v.to_string(),
            StatValue::F32(v) => format!("{v:.3}"),
        }
    }
}

impl std::fmt::Display for StatValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.display())
    }
}

/// One stats field descriptor.
#[derive(Debug, Clone, Copy)]
pub struct StatField {
    /// Stable, kebab-case name used by the CLI and GUI.
    pub name: &'static str,
    /// Human-readable label.
    pub label: &'static str,
    /// Byte offset within block 19's data.
    pub offset: usize,
    /// Value kind.
    pub kind: StatKind,
}

/// Value kind of a stats field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatKind {
    /// `u32` counter.
    U32,
    /// `f32` amount.
    F32,
}

macro_rules! u {
    ($name:literal, $label:literal, $offset:expr) => {
        StatField {
            name: $name,
            label: $label,
            offset: $offset,
            kind: StatKind::U32,
        }
    };
}

macro_rules! f {
    ($name:literal, $label:literal, $offset:expr) => {
        StatField {
            name: $name,
            label: $label,
            offset: $offset,
            kind: StatKind::F32,
        }
    };
}

/// Every editable stats field, in file order. Offsets are relative to the
/// start of block 19's data (the subblock-size dword sits at 0).
pub const STATS_FIELDS: &[StatField] = &[
    u!("total-people-wasted", "People wasted by player", 4),
    u!("people-wasted-by-others", "People wasted by others", 8),
    u!("cars-exploded", "Cars exploded", 12),
    u!("boats-exploded", "Boats exploded", 16),
    u!("tires-popped", "Tires popped", 20),
    u!("bullets-fired", "Bullets fired", 24),
    u!("males-wasted", "Males wasted", 36),
    u!("females-wasted", "Females wasted", 40),
    u!("cops-wasted", "Cops wasted", 44),
    u!("cubans-wasted", "Cubans wasted", 48),
    u!("haitians-wasted", "Haitians wasted", 52),
    u!("street-wannabes-wasted", "Street wannabes wasted", 56),
    u!("diaz-gang-members-wasted", "Diaz gang members wasted", 60),
    u!("security-guards-wasted", "Security guards wasted", 64),
    u!("bikers-wasted", "Bikers wasted", 68),
    u!(
        "vercetti-gang-members-wasted",
        "Vercetti gang members wasted",
        72
    ),
    u!("golfers-wasted", "Golfers wasted", 76),
    u!("ambulance-workers-wasted", "Ambulance workers wasted", 84),
    u!("firefighters-wasted", "Firefighters wasted", 88),
    u!("criminals-wasted", "Criminals wasted", 92),
    u!("prostitutes-wasted", "Prostitutes wasted", 100),
    u!("helicopters-exploded", "Helicopters exploded", 120),
    f!("progress-made", "Progress made", 124),
    f!("total-progress", "Total completion point", 128),
    u!("explosives-kgs-used", "Explosives used (kg)", 132),
    u!("bullets-that-hit", "Bullets that hit", 136),
    u!("head-shots", "Head shots", 140),
    u!("wanted-stars-got", "Wanted stars attained", 144),
    u!("wanted-stars-avoided", "Wanted stars evaded", 148),
    u!("times-busted", "Times busted", 152),
    u!("times-wasted", "Times wasted", 156),
    u!("days-passed-in-game", "Days passed in game", 160),
    u!("safehouse-visits", "Number of save games made", 164),
    u!("resprays-count", "Resprays done", 168),
    f!(
        "max-insane-jump-distance",
        "Longest insane jump distance",
        172
    ),
    f!("max-insane-jump-height", "Highest insane jump height", 176),
    u!("max-insane-jump-flips", "Most insane jump flips", 180),
    u!("max-insane-jump-rotation", "Best insane jump rotation", 184),
    u!("max-insane-jump-rating", "Best insane stunt rating", 188),
    u!("unique-jumps-passed", "Unique jumps completed", 192),
    u!("unique-jumps-count", "Unique jumps total", 196),
    u!("mission-attempts", "Mission attempts", 200),
    u!("taxi-passengers", "Passengers delivered (taxi)", 204),
    u!("taxi-cash", "Taxi cash earned", 208),
    u!("porn-leaflets-visible", "Porn leaflets visible", 224),
    u!("distance-on-foot-m", "Distance travelled on foot (m)", 232),
    f!("distance-in-cars-m", "Distance travelled in cars (m)", 236),
    f!(
        "distance-on-bikes-m",
        "Distance travelled on bikes (m)",
        240
    ),
    f!(
        "distance-in-boats-m",
        "Distance travelled in boats (m)",
        244
    ),
    f!(
        "distance-in-golf-carts-m",
        "Distance travelled in golf carts (m)",
        248
    ),
    f!(
        "distance-in-helicopters-m",
        "Distance travelled in helicopters (m)",
        252
    ),
    f!(
        "distance-in-planes-m",
        "Distance travelled in planes (m)",
        256
    ),
    u!("people-saved-in-ambulance", "People saved (paramedic)", 260),
    u!(
        "criminals-wasted-in-vigilante",
        "Criminals killed (vigilante)",
        264
    ),
    u!(
        "fires-extinguished",
        "Fires extinguished (firefighter)",
        268
    ),
    u!("highest-vigilante-level", "Highest vigilante level", 272),
    u!("highest-ambulance-level", "Highest paramedic level", 276),
    u!(
        "highest-firefighter-level",
        "Highest firefighter level",
        280
    ),
    u!("photos-taken", "Photographs taken", 284),
    u!("rampages-passed", "Rampages passed", 288),
    u!("rampages-count", "Rampages total", 292),
    u!("main-missions-count", "Main storyline missions count", 296),
    u!("flight-time-ms", "Time spent flying (ms)", 300),
    u!("times-drowned", "Times drowned", 304),
    u!("seagulls-sniped", "Seagulls sniped", 308),
    f!("weapon-budget", "Money spent on weapons", 312),
    f!("fashion-budget", "Money spent on fashion", 316),
    f!("loan-shark-visits", "Loan shark visits", 320),
    f!("stores-knocked-off", "Stores knocked off", 324),
    f!("movie-stunts", "Movie stunts done", 328),
    f!(
        "assassination-contracts",
        "Assassination contracts done",
        332
    ),
    f!("pizzas-delivered", "Pizzas delivered", 336),
    f!("garbage-pickups-made", "Garbage pickups made", 340),
    f!("ice-creams-sold", "Ice creams sold", 344),
    f!("top-shooting-range-score", "Top shooting range score", 348),
    f!("shooting-range-accuracy", "Shooting range accuracy", 352),
    u!("longest-wheelie-time-ms", "Longest wheelie time (ms)", 356),
    u!("longest-stoppie-time-ms", "Longest stoppie time (ms)", 360),
    u!(
        "longest-two-wheels-time-ms",
        "Longest two wheels time (ms)",
        364
    ),
    u!(
        "longest-wheelie-distance-m",
        "Longest wheelie distance (m)",
        368
    ),
    u!(
        "longest-stoppie-distance-m",
        "Longest stoppie distance (m)",
        372
    ),
    f!(
        "longest-two-wheels-distance-m",
        "Longest two wheels distance (m)",
        376
    ),
    f!("property-budget", "Money spent on property", 380),
    f!("auto-repair-budget", "Money spent on vehicle repairs", 384),
    u!("property-destroyed", "Property destroyed value", 388),
    u!("owned-property-count", "Properties owned", 392),
    u!("bloodring-kills", "Bloodring kills", 396),
    u!(
        "longest-time-in-bloodring-ms",
        "Longest time in bloodring (ms)",
        400
    ),
    f!("highest-media-attention", "Highest media attention", 419),
    u!("bikers-race-record-ms", "Bikers race record (ms)", 423),
    u!("hilary-race-record-ms", "Hilary race record (ms)", 427),
    u!("dirtring-record-ms", "Dirtring record (ms)", 431),
    u!("rc-plane-record-ms", "RC Baron record (ms)", 435),
    u!("rc-car-record-ms", "RC Bandit record (ms)", 439),
    u!("rc-helicopter-record-ms", "RC Raider record (ms)", 443),
    u!(
        "sunshine-track-1-record-ms",
        "Sunshine Autos track 1 record (ms)",
        447
    ),
    u!(
        "sunshine-track-2-record-ms",
        "Sunshine Autos track 2 record (ms)",
        451
    ),
    u!(
        "sunshine-track-3-record-ms",
        "Sunshine Autos track 3 record (ms)",
        455
    ),
    u!(
        "sunshine-track-4-record-ms",
        "Sunshine Autos track 4 record (ms)",
        459
    ),
    u!(
        "sunshine-track-5-record-ms",
        "Sunshine Autos track 5 record (ms)",
        463
    ),
    u!(
        "sunshine-track-6-record-ms",
        "Sunshine Autos track 6 record (ms)",
        467
    ),
    u!(
        "downtown-chopper-record-ms",
        "Downtown Chopper checkpoint record (ms)",
        471
    ),
    u!(
        "ocean-beach-chopper-record-ms",
        "Ocean Beach Chopper checkpoint record (ms)",
        475
    ),
    u!(
        "vice-point-chopper-record-ms",
        "Vice Point Chopper checkpoint record (ms)",
        479
    ),
    u!(
        "little-haiti-chopper-record-ms",
        "Little Haiti Chopper checkpoint record (ms)",
        483
    ),
    u!(
        "pcj-playground-record-ms",
        "PCJ Playground record (ms)",
        487
    ),
    u!("trial-by-dirt-record-ms", "Trial by Dirt record (ms)", 491),
    u!("test-track-record-ms", "Test Track record (ms)", 495),
    u!("cone-crazy-record-ms", "Cone Crazy record (ms)", 499),
    u!("hotring-record-ms", "Hotring record (ms)", 503),
    u!("hotring-lap-record-ms", "Hotring lap record (ms)", 507),
    u!(
        "checkpoint-charlie-record-ms",
        "Checkpoint Charlie record (ms)",
        511
    ),
    u!(
        "highest-score-in-shootist",
        "Highest score in The Shootist",
        515
    ),
    u!(
        "best-percentage-in-shootist",
        "Best percentage in The Shootist",
        519
    ),
    u!("drug-deals-made", "Drug deals made", 523),
    u!(
        "highest-score-in-beach-ball",
        "Highest score in beach ball",
        527
    ),
    u!("hotring-best-result", "Best Hotring result", 535),
    u!("peds-killed-in-game", "Peds killed this game", 539),
    u!("total-peds-killed", "Total peds killed", 543),
    u!("cheat-rating", "Cheat rating (times cheated)", 555),
];

impl SaveFile {
    /// Looks up a stats field by name.
    pub fn stat_field(name: &str) -> Result<&'static StatField> {
        STATS_FIELDS
            .iter()
            .find(|field| field.name == name)
            .ok_or_else(|| Error::UnknownField(name.to_string()))
    }

    /// Reads a stats field by name.
    pub fn stat(&self, name: &str) -> Result<StatValue> {
        let field = SaveFile::stat_field(name)?;
        match field.kind {
            StatKind::U32 => Ok(StatValue::U32(self.read_u32(STATS, field.offset)?)),
            StatKind::F32 => Ok(StatValue::F32(self.read_f32(STATS, field.offset)?)),
        }
    }

    /// Writes a stats field by name. The value's kind must match the field.
    pub fn set_stat(&mut self, name: &str, value: StatValue) -> Result<()> {
        let field = SaveFile::stat_field(name)?;
        match (field.kind, value) {
            (StatKind::U32, StatValue::U32(v)) => self.write_u32(STATS, field.offset, v),
            (StatKind::U32, StatValue::I32(v)) => self.write_u32(STATS, field.offset, v as u32),
            (StatKind::F32, StatValue::F32(v)) => self.write_f32(STATS, field.offset, v),
            _ => Err(Error::InvalidValue {
                field: field.name,
                reason: "value kind does not match the field type".into(),
            }),
        }
    }

    /// Overall completion as a percentage (0..=100), or `None` if the total
    /// marker is zero.
    pub fn completion_percent(&self) -> Result<Option<f32>> {
        let made = self.read_f32(STATS, 124)?;
        let total = self.read_f32(STATS, 128)?;
        if total <= 0.0 {
            Ok(None)
        } else {
            Ok(Some((made / total * 100.0).clamp(0.0, 100.0)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::synthetic_save;

    #[test]
    fn field_offsets_are_unique_and_in_bounds() {
        let mut seen = std::collections::HashSet::new();
        for field in STATS_FIELDS {
            assert!(
                seen.insert(field.offset),
                "duplicate offset {} for {}",
                field.offset,
                field.name
            );
            assert!(
                field.offset + 4 <= 0x258,
                "{} overruns the block",
                field.name
            );
        }
    }

    #[test]
    fn reads_and_writes_stats() {
        let mut save = synthetic_save();
        assert_eq!(
            save.stat("total-people-wasted").unwrap(),
            StatValue::U32(42)
        );
        assert_eq!(save.stat("weapon-budget").unwrap(), StatValue::F32(2500.0));
        save.set_stat("total-people-wasted", StatValue::U32(1000))
            .unwrap();
        save.set_stat("weapon-budget", StatValue::F32(99.5))
            .unwrap();
        assert_eq!(
            save.stat("total-people-wasted").unwrap(),
            StatValue::U32(1000)
        );
        assert_eq!(save.stat("weapon-budget").unwrap(), StatValue::F32(99.5));
    }

    #[test]
    fn unknown_stat_name_is_an_error() {
        let save = synthetic_save();
        assert!(matches!(
            save.stat("not-a-stat"),
            Err(Error::UnknownField(_))
        ));
    }

    #[test]
    fn kind_mismatch_is_an_error() {
        let mut save = synthetic_save();
        assert!(save.set_stat("weapon-budget", StatValue::U32(1)).is_err());
    }

    #[test]
    fn completion_percent_computes() {
        let save = synthetic_save();
        let percent = save.completion_percent().unwrap().unwrap();
        assert!((percent - 6.25).abs() < 0.01); // 0.0125 / 0.2
    }
}
