#[macro_use] extern crate rocket;

use std::env;
use figment::{Figment, providers::{Format, Toml, Env}};
use lazy_static::lazy_static;
use rocket::{fairing::AdHoc, fs::{relative, FileServer}};
use rocket::tokio;
use rocket_db_pools::{Connection, Database};
use log::{error, debug, info};
use tracing_subscriber::fmt;
use tracing_subscriber::prelude::*;
use serde_json::Result;

mod config;
mod db;
mod mqtt;
mod structs;

use crate::config::AppConfig;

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

// Lists all nodes, and their basic info.
#[get("/api/nodes")]
async fn nodes(mut db: Connection<YAMSDatabase>) -> String {
    let rows = sqlx::query_as!(structs::Node, "SELECT * FROM Node")
        .fetch_all(&mut **db)
        .await
        .unwrap();

    debug!("Nodes: {:?}", rows);
    let string = serde_json::to_string(&rows).unwrap();
    string
}

/// Lists all the info for a specific node.
/// This checks all tables for ALL Data with the nodeid.
#[get("/api/nodes/<nodeid>")]
async fn node_id(mut db: Connection<YAMSDatabase>, nodeid: i64) -> String {
    // Retrieve the basic node info
    let nodeinfo = sqlx::query_as!(structs::Node, "SELECT * FROM Node WHERE num = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for Messages from the node
    let messages = sqlx::query_as!(structs::Messages, "SELECT id, sender, destination, time, message, reply_id FROM Messages WHERE sender = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for Location History from the node
    let location_history = sqlx::query_as!(structs::LocationHistory, "SELECT time, longitude, latitude, altitude, precision_bits FROM NodeLocation WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for Telemetry from the node
    let telemetry = sqlx::query_as!(structs::Telemetry, "SELECT * FROM NodeTelemetry WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Look for the Nodes Neighbours
    let forward_neighbours = sqlx::query_as!(structs::ForwardNeighbours, "SELECT * FROM NodeNeighbours WHERE id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();
    let backward_neighbours = sqlx::query_as!(structs::BackwardNeighbours, "SELECT * FROM NodeNeighbours WHERE neighbour_id = ?", nodeid)
        .fetch_all(&mut **db)
        .await
        .unwrap();

    // Calculate the 'loudness' of the node (Packets % and datatype breakdown
    

    // debug!("Nodes: {:?}", rows);
    // let string = serde_json::to_string(&rows).unwrap();
    // string
    "not-implemented".to_string()
}

#[rocket::main]
async fn main() {
    // Initialise Logging
    // This overwrote rocket's nice looking logging, why tf does it do that?
    // Why does rocket not tell me at all how to use their logging?
    // is it only inside the rocket launch??
    // do I just have to make this not output the ugliest shit and include colour/emoji/whatever?
    let log_level = &CONFIG.logging.level;
    tracing_subscriber::registry()
        .with(fmt::layer().compact())
        .init();

    // Build the rocket site, but don't launch anything yet.
    let rocket = rocket::build()
        .mount("/", routes![index])
        .mount("/", routes![nodes])
        .mount("/", routes![node_id])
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