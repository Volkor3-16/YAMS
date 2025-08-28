use std::time::Duration;
use rumqttc::{MqttOptions, AsyncClient, QoS};

use crate::CONFIG;

pub async fn connect_mqtt() {
    static MQTT_ID: &str = "YAMS - 0.1.0";
    let mut options = MqttOptions::new(MQTT_ID, &CONFIG.mqtt.ip, CONFIG.mqtt.port);
    options.set_credentials(&CONFIG.mqtt.username, &CONFIG.mqtt.password);
    options.set_keep_alive(Duration::from_secs(60));

    // Actually Connect!
    let (mut client, mut eventloop) = AsyncClient::new(options, 10);
    client.subscribe(&CONFIG.mqtt.topic, QoS::ExactlyOnce).await.expect("Failed to subscribe to topic");

    debug!("Listening to MQTT: {}", &CONFIG.mqtt.topic);
    loop {
        let notification = eventloop.poll().await.unwrap();
    }
}

