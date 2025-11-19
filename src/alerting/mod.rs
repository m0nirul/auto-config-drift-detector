pub mod email;
pub mod service;
pub trait Notifier {
    fn send_notification(&self, message: &str) -> Result<(), Box<dyn std::error::Error>>;
}
