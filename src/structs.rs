use serde::{Deserialize, Serialize};

/// Struct to serialize Node rows into JSON
/// We only use this for building a List of Nodes
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Node {
    pub num: i64,
    pub user_id: Option<String>,
    pub user_lname: Option<String>,
    pub user_sname: Option<String>,
    pub hw_model: Option<i64>,
    pub is_licensed: Option<i64>,
    pub role: Option<i64>,
    pub battery_level: Option<i64>,
    pub voltage: Option<f64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub altitude: Option<i64>,
    pub precision_bits: Option<i64>,
    pub first_heard: Option<i64>,
    pub last_heard: Option<i64>,
    pub channel_util: Option<f64>,
    pub airutiltx: Option<f64>,
    pub channel: Option<i64>,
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
    pub reply_id: Option<i64>
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct LocationHistory {
    pub time: i64,
    pub longitude: f64,
    pub latitude: f64,
    pub altitude: Option<i64>,
    pub precision_bits: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Telemetry {
    pub time: i64,
    pub battery_level: Option<i64>,
    pub voltage: Option<f64>,
    pub channel_util: Option<f64>,
    pub airutiltx: Option<f64>,
    pub temperature: Option<f64>,
    pub relative_humidity: Option<f64>,
    pub barometric_pressure: Option<f64>,
    pub gas_resistance: Option<f64>,
    pub iaq: Option<i64>,
    pub distance: Option<f64>,
    pub lux: Option<f64>,
    pub wind_direction: Option<f64>,
    pub wind_speed: Option<f64>,
    pub wind_gust: Option<f64>,
    pub wind_lull: Option<f64>,
    pub radiation: Option<f64>,
    pub rainfall_1h: Option<f64>,
    pub rainfall_24h: Option<f64>,
    pub pm10: Option<f64>,
    pub pm25: Option<f64>,
    pub pm100: Option<f64>,
    pub co2: Option<f64>,
    pub heart_bpm: Option<i64>,
    pub sp_o2: Option<f64>,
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