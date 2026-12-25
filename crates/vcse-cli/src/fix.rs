//! `vcse fix`: recompute the checksum and rewrite the save.

use vcsave::SaveFile;

use crate::cli::OutputArgs;
use crate::AppResult;

/// Runs the `fix` command.
pub fn run(args: &OutputArgs) -> AppResult<()> {
    let target = args.write_target().map_err(crate::AppError::from)?;
    let save =
        SaveFile::open(&args.file).map_err(|err| format!("{}: {err}", args.file.display()))?;
    if save.checksum_ok() {
        println!("checksum already OK ({:#010x})", save.stored_checksum());
    } else {
        println!(
            "repairing checksum (stored value was {:#010x})",
            save.stored_checksum()
        );
    }
    save.save_to(&target)?;
    println!("wrote {}", target.display());
    Ok(())
}
