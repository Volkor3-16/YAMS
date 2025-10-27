#[macro_use] extern crate rocket;

use std::env;
use figment::{Figment, providers::{Format, Toml, Env}};
use lazy_static::lazy_static;
use meshtastic::protobufs::PortNum;
use rocket::{fairing::AdHoc, fs::{relative, FileServer}};
use rocket::tokio;
use rocket_db_pools::{Connection, Database};
use log::{debug, info};
use tracing_subscriber::{fmt, EnvFilter};
use tracing_subscriber::prelude::*;

mod config;
mod db;
mod mqtt;
mod structs;

use crate::{config::AppConfig, structs::{FullNode, Neighbours, NodeLoudness}};

// Setup the config globally because I can't figure out how to pass it to functions I don't call directly.
// This is evaluated at runtime, and not compilation. \o/
// Also, we try to merge configs. so envvars > config > defaults > error
lazy_static! {
    pub static ref CONFIG: AppConfig = {
        let config = Figment::new()
            .merge(Toml::file("config.toml"))
            .merge(Env::prefixed("yams_"))
            .extract()
            .unwrap_or_default();
        info!("Loaded Config!");
        debug!("full config: {:?}", config);
        config
    };
}

#[get("/")]
fn index() -> &'static str {
    "We should probably serve the dashboard here lmao."
}

#[derive(Database)]
#[derive(Clone)]
#[database("yamsmesh")]
struct YAMSDatabase(sqlx::SqlitePool);

//
// API
//

/// Lists all nodes, and their basic info.
#[get("/api/nodes")]
async fn nodes(mut db: Connection<YAMSDatabase>) -> String {
    let rows = sqlx::query_as!(structs::Node, "SELECT * FROM Node")
        .fetch_all(&mut **db)
        .await
        .unwrap();

    serde_json::to_string(&rows).unwrap()
}

/// Lists all the info for a specific node.
/// This checks all tables for ALL Data with the nodeid.
#[get("/api/nodes/<nodeid>")]
async fn node_id(mut db: Connection<YAMSDatabase>, nodeid: i64) -> String {
    // Retrieve the basic node info
    let nodeinfo = sqlx::query_as!(structs::Node, "SELECT * FROM Node WHERE num = ?", nodeid)
        .fetch_one(&mut **db)
        .await
        .unwrap();

    // Look for Messages from the node
    let messages = sqlx::query_as!(structs::Messages, "SELECT * FROM Messages WHERE sender = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for Location History from the node
    let location_history = sqlx::query_as!(structs::LocationHistory, "SELECT time, longitude, latitude, altitude, precision_bits FROM NodeLocation WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for Telemetry from the node
    let telemetry = sqlx::query_as!(structs::Telemetry, "SELECT time, battery_level, voltage, channel_util, airutiltx, temperature, relative_humidity, barometric_pressure, gas_resistance, iaq, distance, lux, wind_direction, wind_speed, wind_gust, wind_lull, radiation, rainfall_1h, rainfall_24h, pm10, pm25, pm100, co2, heart_bpm, sp_o2, body_temperature FROM NodeTelemetry WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for the Nodes Neighbours
    // We need to get both forward and backward separately.
    let forward_neighbours = sqlx::query_as!(structs::ForwardNeighbours, "SELECT neighbour_id, time, snr FROM NodeNeighbours WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();
    let backward_neighbours = sqlx::query_as!(structs::BackwardNeighbours, "SELECT id, time, snr FROM NodeNeighbours WHERE neighbour_id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    let neighbours = Neighbours {
        forward_neighbours,
        backward_neighbours
    };

    // Calculate the 'loudness' of the node (Packets % and datatype breakdown)
    let packets = sqlx::query!(
            r#"
            SELECT packet_type, COUNT(*) as count
            FROM Packets 
            WHERE sender = ?
            GROUP BY packet_type
            "#,
            nodeid
        )
        .fetch_all(&mut **db)
        .await
        .unwrap();

    let mut loudness = NodeLoudness { 
        text_message: 0, 
        position: 0, 
        nodeinfo: 0, 
        routing: 0, 
        telemetry: 0, 
        traceroute: 0 
    };

    // Iterate over the SQL result and update the fields
    // for row in packets {
    //     match row.packet_type {
    //         Some("TEXT_MESSAGE") => loudness.text_message = row.count.unwrap_or(0) as u32,
    //         Some("POSITION") => loudness.position = row.count.unwrap_or(0) as u32,
    //         Some("NODEINFO") => loudness.nodeinfo = row.count.unwrap_or(0) as u32,
    //         Some("ROUTING") => loudness.routing = row.count.unwrap_or(0) as u32,
    //         Some("TELEMETRY") => loudness.telemetry = row.count.unwrap_or(0) as u32,
    //         Some("TRACEROUTE") => loudness.traceroute = row.count.unwrap_or(0) as u32,
    //         _ => {} // Ignore unknown packet types
    //     }
    // }


    // debug!("Nodes: {:?}", rows);
    let fullnode = FullNode { 
        node: nodeinfo, 
        messages, 
        location_history, 
        telemetry, 
        neighbours, 
        nodeloudness: loudness
    };
    serde_json::to_string(&fullnode).unwrap()
}

/// Lists all nodes and their neighbours
/// This only returns one 'link' per neighbour connection.
/// and is meant for generating the nodegraph.
#[get("/api/nodeneighbours")]
async fn node_neighbours(mut db: Connection<YAMSDatabase>) -> String {
    let neighbours = sqlx::query_as!(
        structs::NodeNeighbour,
        r#"
        WITH ordered AS (
            SELECT
                id,
                neighbour_id,
                time,
                snr,
                ROW_NUMBER() OVER (
                    PARTITION BY 
                        CASE WHEN id < neighbour_id THEN id ELSE neighbour_id END,
                        CASE WHEN id < neighbour_id THEN neighbour_id ELSE id END
                    ORDER BY time DESC
                ) AS rn
            FROM NodeNeighbours
        )
        SELECT id, neighbour_id, time, snr
        FROM ordered
        WHERE rn = 1
        ORDER BY id, neighbour_id;
        "#
    )
    .fetch_all(&mut **db)
    .await
    .unwrap();

    trace!("Node Neighbours: {neighbours:?}");
    serde_json::to_string(&neighbours).unwrap()
}

#[rocket::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer().compact())
        .with(EnvFilter::new(&CONFIG.logging.level))
        .init();

    // Build the rocket site, but don't launch anything yet.
    let _rocket = rocket::build()
        .mount("/", routes![index])
        .mount("/", routes![nodes])
        .mount("/", routes![node_id])
        .mount("/", routes![node_neighbours])
        .mount("/static", FileServer::from(relative!("static"))) // Serve files from ./static/
        .attach(YAMSDatabase::init()) // Initialises the DB
        .attach(AdHoc::on_liftoff("MQTT Launcher", |rocket| {
            Box::pin(async move {
                // Grab the db_pool during launch
                let db_pool = YAMSDatabase::fetch(rocket).unwrap().clone();
                // Lets run some Migrations!
                info!("Running DB Migrations!");
                sqlx::migrate!("./migrations").run(&*db_pool).await.expect("Failed to run migrations");

                // Pass it to a new MQTT Client Thread
                tokio::spawn(async move {
                    mqtt::connect_mqtt(db_pool).await;
                });
            })
        }))
        .launch().await;
}