//! `vcse edit`: apply field edits to a save file.

use vcsave::data::weapon_name;
use vcsave::{SaveFile, StatKind, StatValue, WeaponSlot, WEAPON_SLOTS};

use crate::cli::EditArgs;
use crate::AppResult;

/// Runs the `edit` command.
pub fn run(args: &EditArgs) -> AppResult<()> {
    let target = args.output.write_target().map_err(crate::AppError::from)?;
    let mut save = SaveFile::open(&args.output.file)
        .map_err(|err| format!("{}: {err}", args.output.file.display()))?;
    let changes = apply(&mut save, args)?;
    save.save_to(&target)?;
    for change in &changes {
        println!("{change}");
    }
    println!("wrote {}", target.display());
    Ok(())
}

/// Applies every requested edit, returning one human-readable line per field.
fn apply(save: &mut SaveFile, args: &EditArgs) -> AppResult<Vec<String>> {
    let mut changes = Vec::new();
    apply_scalars(save, args, &mut changes)?;
    apply_identity(save, args, &mut changes)?;
    apply_flags(save, args, &mut changes)?;
    apply_weapons(save, args, &mut changes)?;
    apply_stats(save, args, &mut changes)?;
    apply_missions(save, args, &mut changes)?;
    Ok(changes)
}

/// Applies the single-value numeric and text fields.
fn apply_scalars(save: &mut SaveFile, args: &EditArgs, changes: &mut Vec<String>) -> AppResult<()> {
    macro_rules! set {
        ($get:ident, $set:ident, $label:literal, $value:expr) => {
            if let Some(value) = $value {
                let old = save.$get()?;
                save.$set(value)?;
                changes.push(format!("{}: {old} -> {value}", $label));
            }
        };
    }

    if let Some(name) = &args.name {
        let old = save.save_name()?;
        save.set_save_name(name)?;
        changes.push(format!("name: {old} -> {name}"));
    }
    set!(money, set_money, "money", args.money);
    set!(
        displayed_money,
        set_displayed_money,
        "displayed money",
        args.displayed_money
    );
    set!(
        hidden_packages_collected,
        set_hidden_packages_collected,
        "hidden packages",
        args.packages
    );
    set!(player_health, set_player_health, "health", args.health);
    set!(player_armor, set_player_armor, "armor", args.armor);
    set!(max_health, set_max_health, "max health", args.max_health);
    set!(max_armor, set_max_armor, "max armor", args.max_armor);
    set!(
        max_stamina,
        set_max_stamina,
        "max stamina",
        args.max_stamina
    );
    set!(
        max_wanted_level,
        set_max_wanted_level,
        "max wanted level",
        args.max_wanted
    );
    set!(game_hour, set_game_hour, "hour", args.hour);
    set!(game_minute, set_game_minute, "minute", args.minute);
    set!(
        old_weather,
        set_old_weather,
        "old weather",
        args.old_weather
    );
    set!(
        new_weather,
        set_new_weather,
        "new weather",
        args.new_weather
    );
    set!(time_scale, set_time_scale, "time scale", args.time_scale);
    set!(
        milliseconds_per_game_minute,
        set_milliseconds_per_game_minute,
        "ms per game minute",
        args.ms_per_game_minute
    );
    Ok(())
}

/// Applies the identity fields: save name, player model and position.
fn apply_identity(
    save: &mut SaveFile,
    args: &EditArgs,
    changes: &mut Vec<String>,
) -> AppResult<()> {
    if let Some(model) = args.model {
        let old = save.player_model()?;
        save.set_player_model(model)?;
        changes.push(format!("player model: {old} -> {model}"));
    }
    if let Some(name) = &args.model_name {
        save.set_player_model_name(name)?;
        changes.push(format!("player model name: -> {name}"));
    }
    if let Some(position) = &args.position {
        let old: [f32; 3] = save.player_position()?;
        let new = [position[0], position[1], position[2]];
        save.set_player_position(new)?;
        changes.push(format!(
            "position: ({:.2}, {:.2}, {:.2}) -> ({:.2}, {:.2}, {:.2})",
            old[0], old[1], old[2], new[0], new[1], new[2]
        ));
    }
    Ok(())
}

/// Applies the on/off cheat flags.
fn apply_flags(save: &mut SaveFile, args: &EditArgs, changes: &mut Vec<String>) -> AppResult<()> {
    for (flag, value) in args.cheat_flags() {
        if let Some(value) = value {
            apply_flag(save, flag, value)?;
            changes.push(format!("{flag}: {value}"));
        }
    }
    Ok(())
}

/// Applies one named cheat flag.
fn apply_flag(save: &mut SaveFile, flag: &str, value: bool) -> AppResult<()> {
    let result = match flag {
        "infinite-sprint" => save.set_infinite_sprint(value),
        "fast-reload" => save.set_fast_reload(value),
        "fireproof" => save.set_fireproof(value),
        "busted-free" => save.set_busted_free(value),
        "wasted-free" => save.set_wasted_free(value),
        "drive-by" => save.set_drive_by_enabled(value),
        "free-bombs" => save.set_free_bombs(value),
        "free-resprays" => save.set_free_resprays(value),
        "taxi-boost" => save.set_taxi_boost(value),
        other => return Err(format!("unknown flag {other:?}").into()),
    };
    result.map_err(|err| format!("while setting {flag}: {err}").into())
}

/// Applies the `--weapon SLOT=ID[,AMMO]` edits.
fn apply_weapons(save: &mut SaveFile, args: &EditArgs, changes: &mut Vec<String>) -> AppResult<()> {
    for spec in &args.weapons {
        let (slot, weapon) = parse_weapon_spec(spec)?;
        let old = save.weapon(slot)?;
        save.set_weapon(slot, weapon)?;
        changes.push(format!(
            "weapon slot {slot}: {} ({} ammo) -> {} ({})",
            weapon_name(old.weapon).unwrap_or("unknown"),
            old.ammo,
            weapon_name(weapon.weapon).unwrap_or("unknown"),
            weapon.ammo
        ));
    }
    Ok(())
}

/// Parses `SLOT=ID[,AMMO]` into a slot index and weapon entry.
fn parse_weapon_spec(spec: &str) -> AppResult<(usize, WeaponSlot)> {
    let invalid = || format!("weapon spec {spec:?} must look like SLOT=ID[,AMMO]");
    let (slot, rest) = spec.split_once('=').ok_or_else(invalid)?;
    let slot: usize = slot
        .trim()
        .parse()
        .map_err(|_| format!("weapon slot {slot:?} is not a number"))?;
    if slot >= WEAPON_SLOTS {
        return Err(format!("weapon slot {slot} out of range (0..={})", WEAPON_SLOTS - 1).into());
    }
    let (id, ammo) = rest.split_once(',').unwrap_or((rest, ""));
    let weapon: u32 = id
        .trim()
        .parse()
        .map_err(|_| format!("weapon id {id:?} is not a number"))?;
    let ammo: u32 = if ammo.trim().is_empty() {
        0
    } else {
        ammo.trim()
            .parse()
            .map_err(|_| format!("ammo {ammo:?} is not a number"))?
    };
    Ok((slot, WeaponSlot { weapon, ammo }))
}

/// Applies the `--stat NAME=VALUE` edits.
fn apply_stats(save: &mut SaveFile, args: &EditArgs, changes: &mut Vec<String>) -> AppResult<()> {
    for spec in &args.stats {
        let (name, raw) = spec
            .split_once('=')
            .ok_or_else(|| format!("stat spec {spec:?} must look like NAME=VALUE"))?;
        let name = name.trim();
        let field = SaveFile::stat_field(name).map_err(|err| format!("stat {name:?}: {err}"))?;
        let value = match field.kind {
            StatKind::U32 => StatValue::U32(
                raw.trim()
                    .parse::<u32>()
                    .map_err(|_| format!("stat {name} expects a whole number, got {raw:?}"))?,
            ),
            StatKind::F32 => StatValue::F32(
                raw.trim()
                    .parse::<f32>()
                    .map_err(|_| format!("stat {name} expects a number, got {raw:?}"))?,
            ),
        };
        let old = save.stat(name)?;
        save.set_stat(name, value)
            .map_err(|err| format!("stat {name}: {err}"))?;
        changes.push(format!(
            "stat {}: {} -> {}",
            name,
            old.display(),
            value.display()
        ));
    }
    Ok(())
}

/// Applies the `--mission NAME=on|off` edits (PC saves only).
fn apply_missions(
    save: &mut SaveFile,
    args: &EditArgs,
    changes: &mut Vec<String>,
) -> AppResult<()> {
    for spec in &args.missions {
        let (name, passed) = crate::missions::parse_edit(spec)?;
        let old = save
            .mission_passed(name)
            .map_err(|err| format!("mission {name:?}: {err}"))?;
        save.set_mission_passed(name, passed)
            .map_err(|err| format!("mission {name:?}: {err}"))?;
        changes.push(format!(
            "mission {name}: {} -> {}",
            if old { "passed" } else { "not passed" },
            if passed { "passed" } else { "not passed" }
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_spec_parses_with_and_without_ammo() {
        let (slot, weapon) = parse_weapon_spec("3=17,100").unwrap();
        assert_eq!((slot, weapon.weapon, weapon.ammo), (3, 17, 100));
        let (slot, weapon) = parse_weapon_spec("2=14").unwrap();
        assert_eq!((slot, weapon.weapon, weapon.ammo), (2, 14, 0));
    }

    #[test]
    fn weapon_spec_rejects_garbage() {
        assert!(parse_weapon_spec("17").is_err());
        assert!(parse_weapon_spec("10=17").is_err());
        assert!(parse_weapon_spec("3=x").is_err());
        assert!(parse_weapon_spec("3=17,-4").is_err());
    }
}
