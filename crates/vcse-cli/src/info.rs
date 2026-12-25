//! `vcse info`: print a summary of a save file.

use std::path::Path;

use vcsave::SaveFile;

use crate::AppResult;

/// Runs the `info` command.
pub fn run(path: &Path, json: bool) -> AppResult<()> {
    let save = SaveFile::open(path).map_err(|err| format!("{}: {err}", path.display()))?;

    if json {
        let info = save.info()?;
        println!("{}", serde_json::to_string_pretty(&info)?);
        return Ok(());
    }

    let info = save.info()?;
    let checksum = if info.checksum_ok {
        format!("OK ({:#010x})", info.stored_checksum)
    } else {
        format!(
            "MISMATCH (stored {:#010x}, computed {:#010x})",
            info.stored_checksum,
            save.computed_checksum_at_load()
        )
    };
    let completion = match info.completion_percent {
        Some(percent) => format!("{percent:.1}%"),
        None => "n/a".to_string(),
    };
    let missions = match save.mission_states() {
        Ok(states) => format!(
            "{}/{} passed",
            states.iter().filter(|state| state.passed).count(),
            states.len()
        ),
        Err(_) => "not available (mobile script)".to_string(),
    };

    println!("Save file:   {}", path.display());
    println!("Name:        {}", info.save_name);
    println!(
        "Saved:       {}",
        info.timestamp.as_deref().unwrap_or("(not stored)")
    );
    println!("Platform:    {}", info.platform);
    println!("Checksum:    {checksum}");
    println!(
        "Money:       ${} (displayed ${})",
        info.money,
        save.displayed_money()?
    );
    println!("Health:      {:.1}   Armor: {:.1}", info.health, info.armor);
    println!("Packages:    {}/{}", info.packages.0, info.packages.1);
    println!("Clock:       {:02}:{:02}", info.hour, info.minute);
    println!("Completion:  {completion}");
    println!("Missions:    {missions}");
    println!(
        "Blocks:      {}, {} bytes",
        info.block_count, info.file_size
    );
    Ok(())
}
