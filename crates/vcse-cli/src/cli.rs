//! Command line surface of `vcse`, powered by clap's derive API.

use std::path::PathBuf;

use clap::builder::BoolishValueParser;
use clap::{Args, Parser, Subcommand};

/// GTA: Vice City save editor.
#[derive(Parser)]
#[command(
    name = "vcse",
    version,
    about = "Edit Grand Theft Auto: Vice City save files (PC, Android, iOS)",
    subcommand_required = true,
    arg_required_else_help = true,
    allow_negative_numbers = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Print a summary of a save file.
    Info {
        /// Save file to inspect (`GTAVCsf*.b` on PC, `GTA3sf*.b` on mobile).
        file: PathBuf,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// List storyline missions and whether they were passed.
    ///
    /// Only PC saves are supported: the mobile ports ship a different
    /// main.scm whose mission flags live at other variable slots.
    Missions {
        /// Save file to inspect.
        file: PathBuf,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
        /// Only show one group (see `vcse missions` output for names).
        #[arg(long)]
        group: Option<String>,
    },
    /// Edit fields in a save file.
    ///
    /// The result is written to --output, or over the input file with
    /// --force. Nothing is written when neither is given.
    Edit(Box<EditArgs>),
    /// Recompute the checksum and rewrite the save.
    Fix(OutputArgs),
    /// Check GitHub releases for a newer version.
    Update,
}

/// Shared `--output` / `--force` write-target selection.
#[derive(Args)]
pub struct OutputArgs {
    /// Save file to read.
    #[arg(value_name = "FILE")]
    pub file: PathBuf,

    /// Write the result to this path instead of the input file.
    #[arg(long, value_name = "FILE", conflicts_with = "force")]
    pub output: Option<PathBuf>,

    /// Overwrite the input file in place.
    #[arg(long)]
    pub force: bool,
}

impl OutputArgs {
    /// Where an edited save should go: `--output`, `--force` (in place), or
    /// an error telling the user to pick one.
    pub fn write_target(&self) -> Result<PathBuf, String> {
        if let Some(path) = &self.output {
            return Ok(path.clone());
        }
        if self.force {
            return Ok(self.file.clone());
        }
        Err(format!(
            "refusing to touch {} in place: pass --output FILE or --force",
            self.file.display()
        ))
    }
}

#[derive(Args)]
pub struct EditArgs {
    #[command(flatten)]
    pub output: OutputArgs,

    /// New save name (the last mission passed).
    #[arg(long)]
    pub name: Option<String>,

    /// Player money.
    #[arg(long)]
    pub money: Option<i32>,

    /// Money shown on the HUD.
    #[arg(long)]
    pub displayed_money: Option<i32>,

    /// Hidden packages collected so far.
    #[arg(long)]
    pub packages: Option<i32>,

    /// Player health.
    #[arg(long)]
    pub health: Option<f32>,

    /// Player armor.
    #[arg(long)]
    pub armor: Option<f32>,

    /// Maximum health the player can reach.
    #[arg(long)]
    pub max_health: Option<u8>,

    /// Maximum armor the player can reach.
    #[arg(long)]
    pub max_armor: Option<u8>,

    /// Maximum sprint stamina.
    #[arg(long)]
    pub max_stamina: Option<f32>,

    /// Player position as three numbers.
    #[arg(
        long,
        num_args = 3,
        value_names = ["X", "Y", "Z"],
        allow_hyphen_values = true
    )]
    pub position: Option<Vec<f32>>,

    /// Player model id.
    #[arg(long, conflicts_with = "model_name")]
    pub model: Option<u16>,

    /// Player model by name, e.g. "player".
    #[arg(long)]
    pub model_name: Option<String>,

    /// Highest wanted level the police will give.
    #[arg(long)]
    pub max_wanted: Option<u32>,

    /// In-game hour (0..=23).
    #[arg(long)]
    pub hour: Option<u8>,

    /// In-game minute (0..=59).
    #[arg(long)]
    pub minute: Option<u8>,

    /// Old weather type id.
    #[arg(long)]
    pub old_weather: Option<u16>,

    /// New weather type id.
    #[arg(long)]
    pub new_weather: Option<u16>,

    /// Game speed multiplier (1.0 is normal).
    #[arg(long)]
    pub time_scale: Option<f32>,

    /// Real milliseconds per in-game minute (1000 is normal).
    #[arg(long)]
    pub ms_per_game_minute: Option<u32>,

    /// Weapon slot edit, `SLOT=ID[,AMMO]` (e.g. `3=17,100`); repeatable.
    #[arg(long = "weapon", value_name = "SLOT=ID[,AMMO]")]
    pub weapons: Vec<String>,

    /// Stats edit, `NAME=VALUE`; repeatable.
    #[arg(long = "stat", value_name = "NAME=VALUE")]
    pub stats: Vec<String>,

    /// Mission completion edit, `NAME=on|off` (PC saves only); repeatable.
    #[arg(long = "mission", value_name = "NAME=on|off")]
    pub missions: Vec<String>,

    /// Infinite sprint (never tire); takes `on`/`off`, bare flag means on.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub infinite_sprint: Option<bool>,

    /// Faster weapon reload.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub fast_reload: Option<bool>,

    /// Immunity to fire.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub fireproof: Option<bool>,

    /// Keep money when busted.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub busted_free: Option<bool>,

    /// Keep weapons when wasted.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub wasted_free: Option<bool>,

    /// Enable drive-by shooting.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub drive_by: Option<bool>,

    /// Free bombs at 8-Ball's.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub free_bombs: Option<bool>,

    /// Free resprays at Pay 'n' Spray.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub free_resprays: Option<bool>,

    /// Extra height on taxi jumps.
    #[arg(long, value_parser = on_off(), num_args = 0..=1, default_missing_value = "true")]
    pub taxi_boost: Option<bool>,
}

/// A `--flag`/`--flag off` boolean option parser.
fn on_off() -> BoolishValueParser {
    BoolishValueParser::new()
}

impl EditArgs {
    /// All on/off cheat flags, as `(flag, value)` pairs, in flag order.
    pub fn cheat_flags(&self) -> Vec<(&'static str, Option<bool>)> {
        vec![
            ("infinite-sprint", self.infinite_sprint),
            ("fast-reload", self.fast_reload),
            ("fireproof", self.fireproof),
            ("busted-free", self.busted_free),
            ("wasted-free", self.wasted_free),
            ("drive-by", self.drive_by),
            ("free-bombs", self.free_bombs),
            ("free-resprays", self.free_resprays),
            ("taxi-boost", self.taxi_boost),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_edit_flags() {
        let cli = Cli::try_parse_from([
            "vcse", "edit", "in.b", "--money", "1000", "--health", "75.5", "--output", "out.b",
        ])
        .expect("valid invocation");
        let Command::Edit(edit) = &cli.command else {
            panic!("expected edit");
        };
        assert_eq!(edit.money, Some(1000));
        assert_eq!(edit.health, Some(75.5));
        assert_eq!(edit.output.output, Some(PathBuf::from("out.b")));
        assert!(!edit.output.force);
    }

    #[test]
    fn position_takes_three_values() {
        let cli = Cli::try_parse_from([
            "vcse",
            "edit",
            "in.b",
            "--position",
            "1.5",
            "-2",
            "3.25",
            "--force",
        ])
        .expect("valid invocation");
        let Command::Edit(edit) = &cli.command else {
            panic!("expected edit");
        };
        assert_eq!(edit.position.as_deref(), Some(&[1.5, -2.0, 3.25][..]));
    }

    #[test]
    fn output_conflicts_with_force() {
        assert!(
            Cli::try_parse_from(["vcse", "edit", "in.b", "--force", "--output", "out.b",]).is_err()
        );
    }

    #[test]
    fn boolean_flags_take_on_off_or_bare() {
        let cli = Cli::try_parse_from([
            "vcse",
            "edit",
            "in.b",
            "--fireproof",
            "--infinite-sprint",
            "off",
        ])
        .expect("valid");
        let Command::Edit(edit) = &cli.command else {
            panic!("expected edit");
        };
        assert_eq!(edit.fireproof, Some(true));
        assert_eq!(edit.infinite_sprint, Some(false));

        assert!(Cli::try_parse_from(["vcse", "edit", "in.b", "--fireproof", "maybe"]).is_err());
    }
}
