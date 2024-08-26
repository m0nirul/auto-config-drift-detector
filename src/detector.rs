use std::collections::HashMap;

pub struct ConfigDriftDetector {
    current_config: HashMap<String, String>,
    previous_config: HashMap<String, String>,
}

impl ConfigDriftDetector {
    pub fn new() -> Self {
        ConfigDriftDetector {
            current_config: HashMap::new(),
            previous_config: HashMap::new(),
        }
    }

    pub fn load_current_config(&mut self, config: HashMap<String, String>) {
        self.current_config = config;
    }

    pub fn load_previous_config(&mut self, config: HashMap<String, String>) {
        self.previous_config = config;
    }

    pub fn detect_drift(&self) -> bool {
        self.current_config != self.previous_config
    }
}