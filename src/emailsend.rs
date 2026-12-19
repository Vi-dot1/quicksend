use anyhow::{anyhow, bail, ensure};
use lettre::{
    Message, SmtpTransport, Transport,
    message::{
        Attachment, MultiPart, SinglePart,
        header::{self, ContentType},
    },
    transport::smtp::authentication::Credentials,
};
use mime_guess;
use serde::Deserialize;
use std::{
    fs::{self, File},
    io::BufReader,
    path::Path,
};

#[derive(Deserialize, Debug)]
struct UserMailProperties {
    user: String,
    key: String,
    host: String,
    port: u16,
}

pub struct EmailClient {
    data: UserMailProperties,
    mailer: SmtpTransport,
}

impl EmailClient {
    pub fn new(usermailproperties_path: &str) -> anyhow::Result<Self> {
        let file = File::open(usermailproperties_path)?;
        let data: UserMailProperties = serde_json::from_reader(BufReader::new(file))?;

        let credentials = Credentials::new(data.user.clone(), data.key.clone());

        // Create the mailer depending the port
        let mailer = match data.port {
            // Port 465 (Implicit TLS): Encrypts the connection immediately before any data is sent
            465 => SmtpTransport::relay(data.host.as_str()),

            // Port 587 (STARTTLS): Starts as an unencrypted connection and immediately upgrades
            587 => SmtpTransport::starttls_relay(data.host.as_str()),
            _ => {
                bail!("Unsuported SMTP Port: {}", data.port);
            }
        }?
        .credentials(credentials)
        .build();

        Ok(Self { data, mailer })
    }

    fn create_file_attachment(file: &Path) -> anyhow::Result<SinglePart> {
        ensure!(file.exists(), "Invalid filepath");

        let filename = file
            .file_name()
            .ok_or(anyhow!("Could not get filename: {}", file.display()))?
            .to_str()
            // I just want to be clear ok?
            .ok_or(anyhow!(
                "Filename must be UTF-8 to be attached for an email, consider changing the name"
            ))?
            .to_owned();

        let content = fs::read(file)?;

        // We need get the proper mime type from this
        let content_type = ContentType::parse(
            mime_guess::from_path(&filename)
                .first_or_text_plain()
                .essence_str(),
        )?;

        Ok(Attachment::new(filename).body(content, content_type))
    }

    fn create_message(
        &self,
        to: &str,
        subject: &str,
        content: &str,
        file: Option<&Path>,
    ) -> anyhow::Result<Message> {
        // Change file atachment to an empty one if no path is given
        let attachment = if let Some(file) = file {
            Some(EmailClient::create_file_attachment(file)?)
        } else {
            None
        };

        let msg = Message::builder()
            .from(self.data.user.parse()?)
            .to(to.parse()?)
            .subject(subject);

        let msg = match attachment {
            Some(attachment) => msg.multipart(
                MultiPart::mixed()
                    .singlepart(SinglePart::plain(String::from(content)))
                    .singlepart(attachment),
            )?,
            None => msg.body(String::from(content))?,
        };
        Ok(msg)
    }

    pub fn compose_and_send(
        &self,
        to: &str,
        subject: &str,
        content: &str,
        file: Option<&Path>,
    ) -> anyhow::Result<()> {
        let msg = self.create_message(to, subject, content, file)?;
        self.send_msg(msg)?;
        Ok(())
    }

    pub fn send_msg(&self, msg: Message) -> anyhow::Result<()> {
        self.mailer.send(&msg)?;
        Ok(())
    }
}

#[cfg(test)]
mod MsgIntegrity {
    use crate::emailsend::EmailClient;
    use anyhow::Ok;
    use std::path::Path;

    #[test]
    fn check_msg_only_text() -> anyhow::Result<()> {
        let client = EmailClient::new("mailCredentials.json")?;

        let msg = client.create_message(
            "samplemail@provider.com",
            "Sample Message",
            "Hello World",
            None,
        )?;
        println!("{:?}", msg);
        Ok(())
    }

    #[test]
    fn check_msg_attachment() -> anyhow::Result<()> {
        let client = EmailClient::new("mailCredentials.json")?;

        let path = Path::new("mailCredentials.json");
        let msg = client.create_message(
            "samplemail@provider.com",
            "Sample Message",
            "Hello World",
            Some(path),
        )?;
        println!("{:?}", msg);
        Ok(())
    }
}
