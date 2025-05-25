use crate::config::AlertingConfig;
use crate::alerting::email::EmailAlert;

pub struct AlertingService {
    config: AlertingConfig,
}

impl AlertingService {
    pub fn new(config: AlertingConfig) -> Self {
        Self { config }
    }

    pub fn send_alert(&self, message: &str) {
        let email_alert = EmailAlert::new(self.config.email_config.clone());
        email_alert.send(message);
    }
}