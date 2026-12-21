mod cli;
mod emailsend;
mod files;

use anyhow::anyhow;
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();

    // Argument handling
    let file = if let Some(path) = &cli.attachment {
        Some(path.as_path())
    } else {
        None
    };

    // Had to add it as a closure so the error is not consumed on the first `ok_or`
    let usage_error_msg = || anyhow!("type 'quicksend --help' for more info");

    let to = cli.to.ok_or_else(usage_error_msg)?;
    let subject = cli.subject.ok_or_else(usage_error_msg)?;
    let content = cli.content.ok_or_else(usage_error_msg)?;

    // TODO: Allow for setting in credentials manually
    let client = emailsend::EmailClient::new("mailCredentials.json")?;

    client.compose_and_send(&to, &subject, &content, file)?;
    Ok(())
}
