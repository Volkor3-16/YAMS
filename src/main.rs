
use std::io::{self, BufRead};
use std::time::SystemTime;

use meshtastic::api::StreamApi;
use meshtastic::utils;
use meshtastic::protobufs::*;

use tracing::{debug, error, info, Level};
use tracing_subscriber::{fmt, FmtSubscriber};
use tracing_subscriber::prelude::*;

mod nodes;
mod packets;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialise Logging - this isn't final.
    let subscriber = FmtSubscriber::builder()
        // all events higher than debug are shown
        .with_max_level(Level::DEBUG)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("setting default subscriber failed");

    info!("Y(et) A(nother) M(eshtastic) M(ap) - v0.1.0");

    // set up new connection
    // TODO: setup multiple types
    let stream_api = StreamApi::new();

    // Set Address and port
    // TODO: read from config
    let address = "127.0.0.1:4403".to_string();

    // Connect over TCP
    let tcp_stream = utils::stream::build_tcp_stream(address).await?;
    let (mut decoded_listener, stream_api) = stream_api.connect(tcp_stream).await;
    let config_id = utils::generate_rand_id();
    let stream_api = stream_api.configure(config_id).await?;

    // Read loop, exit with Ctrl+C or disconnecting node.
    while let Some(decoded) = decoded_listener.recv().await {
        // New Message!
        debug!("Received: {:?}", decoded);
        // Parse message
        

        // Save to DB
    }

    // Note that in this specific example, this will only be called when
    // the radio is disconnected, as the above loop will never exit.
    // Typically you would allow the user to manually kill the loop,
    // for example with tokio::select!.
    let _stream_api = stream_api.disconnect().await?;

    Ok(())
}