use clap::Parser;

use crate::cli::ModuleCommand;
use crate::modules::user::cli::UserCommand;

#[derive(Parser)]
struct TestCli {
    #[command(subcommand)]
    command: ModuleCommand,
}

#[test]
fn parses_user_create_admin() {
    let cli = TestCli::try_parse_from(["app", "user", "create-admin", "--email", "a@b.io"]).unwrap();
    let ModuleCommand::User(UserCommand::CreateAdmin { email }) = cli.command;
    assert_eq!(email, "a@b.io");
}

#[test]
fn password_is_not_an_argument() {
    assert!(TestCli::try_parse_from(["app", "user", "create-admin", "--email", "a@b.io", "--password", "x"]).is_err());
}
