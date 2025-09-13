use std::error::Error;
use std::fmt;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use lettre::smtp::authentication::Mechanism;
use lettre::smtp::client::Tls;

pub struct EmailAlert {
    smtp_server: String,
    smtp_port: u16,
    username: String,
    password: String,
    from: String,
    to: String,
    subject: String,
    body: String,
}

impl EmailAlert {
    pub fn new(
        smtp_server: String,
        smtp_port: u16,
        username: String,
        password: String,
        from: String,
        to: String,
        subject: String,
        body: String,
    ) -> Self {
        Self {
            smtp_server,
            smtp_port,
            username,
            password,
            from,
            to,
            subject,
            body,
        }
    }

    pub fn send(&self) -> Result<(), Box<dyn Error>> {
        let email = Message::builder()
            .from(self.from.parse()?)
            .to(self.to.parse()?)
            .subject(&self.subject)
            .body(String::from(&self.body))?;

        let creds = Credentials::new(self.username.clone(), self.password.clone());
        let mailer = SmtpTransport::builder_25(
            &self.smtp_server,
        )
        .credentials(creds)
        .build()?;

        mailer.send(&email)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct EmailError {
    details: String,
}

impl EmailError {
    fn new(msg: &str) -> EmailError {
        EmailError {
            details: msg.to_string(),
        }
    }
}

impl fmt::Display for EmailError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.details)
    }
}

impl Error for EmailError {
    fn description(&self) -> &str {
        &self.details
    }
}