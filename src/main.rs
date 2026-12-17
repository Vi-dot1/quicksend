mod cli;
use clap::Parser;

mod emailsend;

use crate::emailsend::EmailClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = cli::Cli::parse();

    let client = EmailClient::new("mailCredentials.json")?;
    Ok(())
}
