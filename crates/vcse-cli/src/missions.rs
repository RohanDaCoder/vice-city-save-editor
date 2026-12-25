//! `vcse missions`: list storyline missions and their passed state.

use std::path::Path;

use vcsave::{MissionState, SaveFile, MISSION_GROUPS};

use crate::AppResult;

/// Runs the `missions` command.
pub fn run(path: &Path, json: bool, group: Option<&str>) -> AppResult<()> {
    let save = SaveFile::open(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let states = save
        .mission_states()
        .map_err(|err| format!("{}: {err}", path.display()))?;
    let states: Vec<&MissionState> = match group {
        Some(wanted) => {
            let filter = states
                .iter()
                .filter(|state| state.mission.group.eq_ignore_ascii_case(wanted))
                .collect::<Vec<_>>();
            if filter.is_empty() {
                return Err(format!(
                    "no mission group named {wanted:?}; known groups: {}",
                    MISSION_GROUPS.join(", ")
                )
                .into());
            }
            filter
        }
        None => states.iter().collect(),
    };

    if json {
        print_json(&states)?;
        return Ok(());
    }

    let passed = states.iter().filter(|state| state.passed).count();
    println!(
        "Missions passed: {}/{} ({} save)",
        passed,
        states.len(),
        save.platform()?
    );
    let mut current_group = "";
    for state in &states {
        if state.mission.group != current_group {
            current_group = state.mission.group;
            println!("\n{current_group}:");
        }
        println!(
            "  [{}] {}",
            if state.passed { "x" } else { " " },
            state.mission.name
        );
    }
    Ok(())
}

fn print_json(states: &[&MissionState]) -> AppResult<()> {
    let json: Vec<serde_json::Value> = states
        .iter()
        .map(|state| {
            serde_json::json!({
                "group": state.mission.group,
                "name": state.mission.name,
                "flag": state.mission.flag,
                "slot": state.mission.slot,
                "passed": state.passed,
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}

/// Parses a `NAME=on|off` mission edit.
pub fn parse_edit(spec: &str) -> Result<(&str, bool), String> {
    let (name, value) = spec
        .rsplit_once('=')
        .ok_or_else(|| format!("{spec:?}: expected NAME=on|off"))?;
    let passed = match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => true,
        "off" | "false" | "0" | "no" => false,
        other => return Err(format!("{spec:?}: unknown value {other:?} (use on/off)")),
    };
    Ok((name.trim(), passed))
}

#[cfg(test)]
mod tests {
    use super::parse_edit;
    use vcsave::testing::synthetic_save;
    use vcsave::{MISSIONS, MISSION_GROUPS};

    #[test]
    fn parses_mission_edits() {
        assert_eq!(parse_edit("The Party=on").unwrap(), ("The Party", true));
        assert_eq!(parse_edit("Riot=off").unwrap(), ("Riot", false));
        assert_eq!(parse_edit("Riot = 1").unwrap(), ("Riot", true));
        assert!(parse_edit("Riot").is_err());
        assert!(parse_edit("Riot=maybe").is_err());
    }

    #[test]
    fn mission_edits_round_trip_through_the_library() {
        let mut save = synthetic_save();
        assert!(!save.mission_passed("Riot").unwrap());
        let (name, passed) = parse_edit("Riot=on").unwrap();
        save.set_mission_passed(name, passed).unwrap();
        assert!(save.mission_passed("Riot").unwrap());
    }

    #[test]
    fn mission_table_covers_all_groups() {
        for mission in vcsave::MISSIONS {
            assert!(MISSION_GROUPS.contains(&mission.group));
        }
        assert_eq!(MISSIONS.len(), 68);
    }
}
