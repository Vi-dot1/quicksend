use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version = "alpha 0.1",
    about = "A cli to send small mails through the terminal",
    long_about = None
)]

pub struct Cli {
    #[arg(help = "Email address to send the mail to")]
    pub recepient: Option<String>,

    #[arg(help = "Body of the message")]
    pub msg: Option<String>,

    #[arg(help = "Subject of the email")]
    pub subject: Option<String>,

    #[arg(help = "Path to a json files containing the credentials of the sender")]
    pub credentials: Option<String>,

    #[arg(
        short,
        long,
        value_name = "FILE",
        help = "Path to a file to attach in the message"
    )]
    pub attach: Option<PathBuf>,
}
