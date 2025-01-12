/// Full Config Structure to manage application settings
pub struct Config {
    pub connection_type: ConnectionType,
    pub serial_port: Option<String>,
    pub ip_port: Option<String>,
}

/// Enum to define the connection type
#[derive(Default)]
pub enum ConnectionType {
    #[default]
    Tcp,
    Serial,
    Mqtt,
}

