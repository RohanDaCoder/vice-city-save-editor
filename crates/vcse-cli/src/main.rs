//! Entry point: parse the command line and dispatch.

mod cli;
mod edit;
mod fix;
mod info;
mod missions;
mod update;

use std::process::ExitCode;

use clap::Parser as _;

use cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Info { file, json } => info::run(file, *json),
        Command::Missions { file, json, group } => missions::run(file, *json, group.as_deref()),
        Command::Edit(args) => edit::run(args),
        Command::Fix(args) => fix::run(args),
        Command::Update => {
            update::run();
            Ok(())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            if let Some(source) = err.source() {
                eprintln!("caused by: {source}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Application-level error for the binary.
type AppError = Box<dyn std::error::Error>;

/// Result alias used by every subcommand.
type AppResult<T> = Result<T, AppError>;
