mod cli;
mod commands;
mod compose;
mod config;
mod deps;
mod exec;
mod git;
mod infer;
mod install;
mod lock;
mod registration;
mod report;
mod resources;
mod router;
mod state;
mod watch;

use clap::Parser;

use crate::cli::{Cli, Command};

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Up {
            bay,
            from,
            branch,
            build,
        } => commands::up(&bay, from.as_deref(), branch.as_deref(), build),
        Command::Down { bay } => commands::down(&bay),
        Command::Rm { bay, force } => commands::rm(&bay, force),
        Command::Ls { json } => commands::ls(json),
        Command::Watch => watch::run(),
        Command::Init { write } => infer::init(write),
        Command::Update => install::update(),
        Command::Uninstall => install::uninstall(),
    };
    report::finish(result.as_ref().err());
    if result.is_err() {
        std::process::exit(1);
    }
}
