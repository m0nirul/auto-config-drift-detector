pub struct EmailAlert {
    recipient: String,
    subject: String,
    body: String,
}

impl EmailAlert {
    pub fn new(recipient: String, subject: String, body: String) -> Self {
        EmailAlert {
            recipient,
            subject,
            body,
        }
    }
    pub fn send(&self) {
        // Implementation for sending email
        println!("Sending email to {} with subject {}", self.recipient, self.subject);
    }
}