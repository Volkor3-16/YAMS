use std::{env, process};
use figment::{Figment, providers::{Format, Toml, Env}};
use lazy_static::lazy_static;
use log::{error, warn, info, debug, trace};
use rocket::fs::{FileServer, relative};
use rocket::tokio;

mod config;
mod mqtt;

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

#[macro_use] extern crate rocket;


#[get("/")]
fn index() -> &'static str {
    "We should probably serve the dashboard here lmao."
}

//
// API
//

// Lists all nodes, and their basic info.
#[get("/api/nodes")]
fn nodes() -> String {
    "Not Implemented".to_string()
}
// Lists all the info for a specific node.
#[get("/api/nodes/<nodeid>")]
fn node_id(nodeid: &str) -> String {
    "Not Implemented".to_string()
}

#[rocket::main]
async fn main() {
    // Spawn new thread for MQTT
    tokio::spawn(async {
        mqtt::connect_mqtt().await;
    });

    let _rocket = rocket::build()
        .mount("/", routes![index])
        .mount("/static", FileServer::from(relative!("static"))) // Serve files from ./static/
        .launch()
        .await;

}

pub mod built_info {
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}