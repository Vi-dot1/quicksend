mod cli;
mod emailsend;
mod files;

use anyhow::anyhow;
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();

    // Loading credentials
    if let Some(cred) = cli.cred_loading.load {
        files::add_config_file(cred)?;
        println!(
            "Credentials successfuly linked to {:#?}",
            files::cred_file_path()?
        );
        return Ok(());
    }

    if cli.cred_loading.del {
        files::del_current_config()?;
        println!("Deleted linked credentials");
        return Ok(());
    }

    // Attachment
    let file = if let Some(path) = &cli.attachment {
        Some(path.as_path())
    } else {
        None
    };

    // Credentials
    let credentials = if let Some(cred) = cli.using {
        cred
    } else {
        files::cred_file_path()?
    };

    // Had to add it as a closure so the error is not consumed on the first `ok_or`
    let usage_error_msg = || anyhow!("type 'quicksend --help' for more info");

    let to = cli.to.ok_or_else(usage_error_msg)?;
    let subject = cli.subject.ok_or_else(usage_error_msg)?;
    let content = cli.content.ok_or_else(usage_error_msg)?;

    let client = emailsend::EmailClient::new(&credentials)?;

    client.compose_and_send(&to, &subject, &content, file)?;
    Ok(())
}
