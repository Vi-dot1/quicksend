use clap::{Args, Parser};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "Quicksend")]
#[command(
    version = "alpha 0.1",
    about = "A cli to send small mails through the terminal",
    long_about = None
)]
pub struct Cli {
    #[arg(help = "Email address to send the mail to")]
    pub to: Option<String>,

    #[arg(help = "Subject of the email")]
    pub subject: Option<String>,

    #[arg(help = "Body of the message")]
    pub content: Option<String>,

    #[arg(
        short,
        long,
        value_name = "ATTACHMENT_FILE",
        help = "Path to a file to attach in the message"
    )]
    pub attachment: Option<PathBuf>,

    #[arg(
        short,
        long,
        value_name = "CREDS",
        help = "Path to a json file with credentials to use for in a message"
    )]
    pub using: Option<PathBuf>,

    #[command(flatten)]
    pub cred_loading: LoadingCreds,
}

#[derive(Args)]
#[group(required = false, multiple = false)]
pub struct LoadingCreds {
    #[arg(
        short,
        long,
        value_name = "CREDS",
        help = "Symlinks a json file with credentials to load local config"
    )]
    pub load: Option<PathBuf>,

    #[arg(short, long, help = "Deletes symlink in local config")]
    pub del: bool,
}
