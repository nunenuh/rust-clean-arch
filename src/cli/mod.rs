//! Root of terminal commands: `app <module> <command>`. Collects each module's `cli/` input.
//! Plumbing only, no business logic (specs/guides/growing-the-app.md).

use clap::Subcommand;

use crate::modules::user;
use crate::startup::AppState;

#[derive(Debug, Subcommand)]
pub enum ModuleCommand {
    /// User accounts.
    #[command(subcommand)]
    User(user::cli::UserCommand),
}

/// Runs a module command and returns the line to print.
pub async fn run(state: &AppState, command: ModuleCommand) -> anyhow::Result<String> {
    match command {
        ModuleCommand::User(c) => Ok(user::cli::run(&state.user, c, std::io::stdin().lock()).await?),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
