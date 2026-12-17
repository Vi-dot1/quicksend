use lettre::{
    Message, SmtpTransport, Transport,
    address::Envelope,
    message::header,
    transport::{smtp::authentication::Credentials, stub::StubTransport},
};
use serde::Deserialize;
use std::{fs::File, io::BufReader};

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
    pub fn new(usermailproperties_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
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
                return Err(format!("Unsuported SMTP Port: {}", data.port).into());
            }
        }?
        .credentials(credentials)
        .build();

        Ok(Self { data, mailer })
    }

    pub fn create_message(
        &self,
        to: &str,
        subject: &str,
        content: &str,
    ) -> Result<Message, Box<dyn std::error::Error>> {
        let msg = Message::builder()
            .from(self.data.user.parse()?)
            .to(to.parse()?)
            .subject(subject)
            .header(header::ContentType::TEXT_PLAIN)
            .body(String::from(content))?;

        Ok(msg)
    }

    pub fn send_message(&self, msg: Message) -> Result<(), Box<dyn std::error::Error>> {
        self.mailer.send(&msg)?;
        Ok(())
    }

    pub fn send_message_stub(
        &self,
        msg: Message,
    ) -> Result<Vec<(Envelope, String)>, Box<dyn std::error::Error>> {
        let StubMailer = StubTransport::new_ok();

        StubMailer.send(&msg)?;
        let sent = StubMailer.messages();

        Ok(sent)
    }
}

#[test]
fn test_mail() {
    let client = EmailClient::new("mailCredentials.json").unwrap();

    let msg = client
        .create_message(
            "Bob <bobwazowski@gmail.com>",
            "Testing message",
            "This is a test",
        )
        .unwrap();

    let result = client.send_message_stub(msg).unwrap();
    println!("{:?}", result);
    assert_eq!(result.len(), 1);
    assert!(result[0].1.contains("Subject: Testing message"));
    assert!(result[0].1.contains("This is a test"));
}
