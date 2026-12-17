mod emailsend;

use crate::emailsend::EmailClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = EmailClient::new("mailCredentials.json")?;
    Ok(())
}
