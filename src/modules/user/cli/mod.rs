//! `app user <command>`: terminal input. Translates args → usecase → text, like `apiv1/` does for HTTP.

use std::io::BufRead;

use clap::Subcommand;

use super::UserState;
use super::domain::UserError;
use super::usecases::CreateAdminInput;
use crate::shared::domain::Ctx;

#[derive(Debug, Subcommand)]
pub enum UserCommand {
    /// Create an admin user. Reads the password from the first line of stdin, so it never shows in `ps`.
    CreateAdmin {
        #[arg(long)]
        email: String,
    },
}

/// Runs one command as `System` and returns the line to print.
pub async fn run(state: &UserState, command: UserCommand, stdin: impl BufRead) -> Result<String, UserError> {
    match command {
        UserCommand::CreateAdmin { email } => {
            let password = first_line(stdin)?;
            let user = state.create_admin.execute(&Ctx::system(), CreateAdminInput { email, password }).await?;
            Ok(format!("admin created: {} ({})", user.email.as_str(), user.id))
        }
    }
}

fn first_line(mut stdin: impl BufRead) -> Result<String, UserError> {
    let mut line = String::new();
    stdin.read_line(&mut line).map_err(|_| UserError::InvalidPassword)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_owned())
}
