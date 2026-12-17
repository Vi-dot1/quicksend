use anyhow::{anyhow, bail, ensure};
use lettre::{
    Message, SmtpTransport, Transport,
    message::{
        Attachment, MultiPart, SinglePart,
        header::{self, ContentType},
    },
    transport::smtp::authentication::Credentials,
};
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
            // Port 465 (Implicit TLS): Encrypts the connection immediately before any data is sent.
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

        let file_extension = Path::new(&filename)
            .extension()
            .ok_or(anyhow!("Could not get file extension: {}", filename))?
            .to_str()
            .ok_or(anyhow!("File extension is not valid UTF-8"))?;

        let content = fs::read(file)?;
        let content_type = ContentType::parse(file_extension)?;

        Ok(Attachment::new(filename).body(content, content_type))
    }

    pub fn compose_and_send(
        &self,
        to: &str,
        subject: &str,
        content: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let msg = Message::builder()
            .from(self.data.user.parse()?)
            .to(to.parse()?)
            .subject(subject)
            .header(header::ContentType::TEXT_PLAIN)
            .body(String::from(content))?;

        self.send_msg(msg)?;
        Ok(())
    }

    pub fn compose_and_send_with_attachment(
        &self,
        to: &str,
        subject: &str,
        content: &str,
        file: &Path,
    ) -> anyhow::Result<()> {
        let attachment = EmailClient::create_file_attachment(file)?;

        let msg = Message::builder()
            .from(self.data.user.parse()?)
            .to(to.parse()?)
            .subject(subject)
            .header(header::ContentType::TEXT_PLAIN)
            .multipart(
                MultiPart::alternative()
                    .singlepart(
                        SinglePart::builder()
                            .header(header::ContentType::TEXT_PLAIN)
                            .body(String::from(content)),
                    )
                    .singlepart(attachment),
            )?;

        self.send_msg(msg)?;
        Ok(())
    }

    pub fn send_msg(&self, msg: Message) -> anyhow::Result<()> {
        self.mailer.send(&msg)?;
        Ok(())
    }
}
