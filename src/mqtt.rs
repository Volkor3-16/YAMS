use std::time::Duration;
use bytes::Bytes;
use rumqttc::{MqttOptions, AsyncClient, QoS};
use meshtastic::{protobufs::{MeshPacket, ServiceEnvelope}, Message};
use log::{debug, info, warn, error};

use crate::{db, YAMSDatabase, CONFIG};

/// Connects to the MQTT Server
pub async fn connect_mqtt(db_pool: YAMSDatabase) {
    static MQTT_ID: &str = "YAMS - 0.1.0";
    let mut options = MqttOptions::new(MQTT_ID, &CONFIG.mqtt.ip, CONFIG.mqtt.port);
    options.set_credentials(&CONFIG.mqtt.username, &CONFIG.mqtt.password);
    options.set_keep_alive(Duration::from_secs(60));

    // Actually Connect!
    let (mut client, mut eventloop) = AsyncClient::new(options, 10);
    client.subscribe(&CONFIG.mqtt.topic, QoS::AtMostOnce).await.expect("Failed to subscribe to topic");

    debug!("Listening to MQTT: {}", &CONFIG.mqtt.topic);

    // Main Loop (apparently we're safe from hammering the cpu?!?)
    // Read a event... somehow... decode the meshtastic packet.... somehow....decide what to do with the packet....somehow...
    // We'll definitely need to send off the all those steps to async, since this loop needs to be updated constantly!
    loop {
        let notification = eventloop.poll().await.unwrap();


        // Decode the polled event before sending it out
        match notification {
            rumqttc::Event::Incoming(packet) => {
                if let rumqttc::Packet::Publish(publish) = packet {
                    // debug!("MQTT Payload: {:?}",publish.payload);
                    // Decode the payload into a MeshPacket
                    let packet = parse_payload(&publish.payload).await;

                    // Pass the packet through to the final step, DB Handling.
                    // We do this in a new thread, as to not block everything here.
                    // This handles full DB inserts, and figuring out exactly /what/ to insert (and where!).
                    let db_pool_clone = db_pool.clone();
                    tokio::spawn(async move {
                        db::new_packet(packet, db_pool_clone.clone()).await;
                    });

                }
            }
            rumqttc::Event::Outgoing(outgoing) => {
                // We aren't sending shit out. We aren't doing anything here.
            },
        }
    }
}

/// This handles decoding the Mesh Payload and using protobuf to make it a MeshPacket
pub async fn parse_payload(payload: &Bytes) -> MeshPacket {
    match ServiceEnvelope::decode(payload.clone()) {
        Ok(decoded) => {
            info!("Decoded MQTT Packet: {:?}", decoded);
            // Lets figure out what we're gonna do with this packet!
            let packet = match decoded.packet {
                Some(p) => p,
                None => {
                    // Log error and give up handling.
                    error!("Failed to decode packet");
                    Default::default()
                }
            };
            // Pass this to the decider / logger / 
            packet
        },
        Err(e) => {
            //debug!("Failed to decode MQTT Packet (json packet?): {:?}", e);
            Default::default()
        },
    }
}

pub async fn handle_packet(packet: MeshPacket) {
    info!("We have a new packet! {:?}",packet);
}