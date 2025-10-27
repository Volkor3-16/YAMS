use serde::{Deserialize, Serialize};

/// Struct to serialize Node rows into JSON
/// We only use this for building a List of Nodes
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Node {
    pub num: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_lname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_sname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hw_model: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_licensed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub altitude: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision_bits: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_heard: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heard: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_util: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airutiltx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uptime: Option<i64>,
}

// Full Node Information
// This is used for ALL information about a specific node.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct FullNode {
    pub node: Node,
    pub messages: Vec<Messages>,
    pub location_history: Vec<LocationHistory>,
    pub telemetry: Vec<Telemetry>,
    pub neighbours: Neighbours,
    pub nodeloudness: NodeLoudness,
}

/// This is the struct for messages.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Messages {
    pub id: i64, // Packet ID, not Node ID.
    pub sender: i64,
    pub destination: i64,
    pub time: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_id: Option<i64>
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct LocationHistory {
    pub time: i64,
    pub longitude: f64,
    pub latitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub altitude: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision_bits: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Telemetry {
    pub time: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_util: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airutiltx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_humidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barometric_pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_resistance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iaq: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lux: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_direction: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_gust: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_lull: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rainfall_1h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rainfall_24h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm10: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm25: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm100: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heart_bpm: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sp_o2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_temperature: Option<f64>
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Neighbours {
    pub forward_neighbours: Vec<ForwardNeighbours>,
    pub backward_neighbours: Vec<BackwardNeighbours>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct ForwardNeighbours {
    pub neighbour_id: i64,
    pub time: i64,
    pub snr: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct BackwardNeighbours {
    pub id: i64,
    pub time: i64,
    pub snr: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct NodeLoudness {
    pub text_message: i64,
    pub position: i64,
    pub nodeinfo: i64,
    pub routing: i64,
    pub telemetry: i64,
    pub traceroute: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct NodeNeighbour {
    pub id: i64,
    pub neighbour_id: i64,
    pub time: i64,
    pub snr: f64,
}