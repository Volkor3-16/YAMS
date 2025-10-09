use serde::Deserialize;

/// Holds the individual config segments.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub mqtt: MqttConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// Holds the config for the database
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub db_name: String,
}

/// Holds the config for logging
#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

/// Holds the config for the meshtastic node.
#[derive(Debug, Clone, Deserialize)]
pub struct MqttConfig {
    pub ip: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub topic: String,
}

// Defaults
impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 8080,
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            db_name: "yamm.db".to_string(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "INFO".to_string(),
        }
    }
}

impl Default for MqttConfig {
    fn default() -> Self {
        Self {
            ip: "mqtt.meshtastic".to_string(),
            port: 1883,
            username: "meshdev".to_string(),
            password: "large4cats".to_string(),
            topic: "msh/ANZ/#".to_string(),
        }
    }
}
