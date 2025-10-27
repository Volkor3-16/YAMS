use bytes::Bytes;
use log::{debug, info};
use meshtastic::protobufs::telemetry::Variant;
use meshtastic::protobufs::{NeighborInfo, Position, RouteDiscovery, Telemetry, User};
use meshtastic::protobufs::MeshPacket;
use meshtastic::protobufs::mesh_packet::PayloadVariant::Decoded;
use meshtastic::Message;
use crate::YAMSDatabase;

/// Handles all new packets
/// Inserts into the live 'stream' for rocket.
/// Inserts into the Packets Table
/// Decides what the payload actually is, and sends it off for further inserts.
pub async fn new_packet(packet: MeshPacket, db_pool: YAMSDatabase) {
    // Insert the packet into the live stream
    // todo lol

    // Extract the important fields from the MeshPacket
    let packet_clone = packet.clone();
    let nodeid = packet.from; // node ID.
    let time = packet.rx_time;

    // Lets fix up the db pool now.
    let pool: &sqlx::SqlitePool = &db_pool;

    // Lets check if the id / num is 0. if so, we're dropping it.
    if nodeid == 0 {
        return
    }

    // Convert dec to hex for the node id.
    let node_id_hex = format!("!{:08x}", nodeid);

    // Update Last Heard (and First Heard if new)
    let _ = sqlx::query!(
        r#"
        INSERT INTO Node (num, user_id, first_heard, last_heard)
        VALUES (?1, ?2, ?3, ?4)
        ON CONFLICT(num) DO UPDATE SET
            last_heard = excluded.last_heard
        "#,
        nodeid,
        node_id_hex,
        time,
        time
    ).execute(pool).await;

    // What type of Meshtastic packet is this?
    if let Some(Decoded(data)) = packet.payload_variant {
        match data.portnum {
            1 => { // TEXT_MESSAGE_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New TEXT_MESSAGE_APP from {}", name);
                new_message(packet_clone, pool).await;
            },
            3 => { // POSITION_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New POSITION_APP from {}", name);
                new_position(packet_clone, pool).await;
            },
            4 => { // NODEINFO_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New NODEINFO_APP from {}", name);
                new_nodeinfo(packet_clone, pool).await;
            },
            67 => { // TELEMETRY_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New TELEMETRY_APP from {}", name);
                new_telemetry(packet_clone, pool).await;
            },
            70 => { // TRACEROUTE_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New TRACEROUTE_APP from {}", name);
                new_traceroute(packet_clone, pool).await;
            },
            71 => { // NEIGHBORINFO_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New NEIGHBORINFO_APP from {}", name);
            },
            73 => { // MAP_REPORT_APP
                let name = get_nodename_from_num(packet.from.into(), pool).await.unwrap();
                info!("New MAP_REPORT_APP from {}", name);
            }
            _ => { // Do nothing if it's something else.
                return
            }

        }

        
        // Insert the packet to the Packets table
        let _ = sqlx::query!(
            r#"
            INSERT INTO Packets (id, time, sender, destination, packet_type, hop_limit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            "#,
            packet.id,
            time,
            packet.from,
            packet.to,
            data.portnum,
            packet.hop_limit
        ).execute(pool).await;
    }
}

/// Reads the NodeInfo Packet and updates the Node (and last heard)
pub async fn new_nodeinfo(packet: MeshPacket, db: &sqlx::SqlitePool) {

    // Decode payload bytes to a NodeInfo Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload.clone());

        // Lets try decoding again with User instead. lol
        match User::decode(buf) {
            Ok(de) => {
                // Insert / update Node table with only the fields we have
                let _ = sqlx::query!(
                    r#"
                    INSERT INTO Node (num, user_id, user_lname, user_sname, hw_model, role, is_licensed)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                    ON CONFLICT(num) DO UPDATE SET
                        user_id = excluded.user_id,
                        user_lname = excluded.user_lname,
                        user_sname = excluded.user_sname,
                        hw_model = excluded.hw_model,
                        role = excluded.role,
                        is_licensed = excluded.is_licensed
                    "#,
                    packet.from,            // Packet from is the 'id'
                    de.id,                // the !73845643 code or whatever
                    de.long_name,              // Long name
                    de.short_name,             // Short Name
                    de.hw_model,
                    de.role,
                    de.is_licensed
                )
                .execute(db)
                .await;

                debug!("Added NodeInfo to DB");
            },
            Err(e) => {
                info!("Protobuf failed: {:?}", e)
            },
        }
    }
}

/// Reads the TEXT_MESSAGE_APP Packet, and updates the Messages
/// TODO: This ignores decoded messages that we have decrypted, but aren't on the primary channel
/// Probably for the best we don't save and show off peoples private comms, even if we do have access to them.
/// Ideally this could be replaced with a 'is it encrypted?' or 'is the channel the default AQ== channel'
/// or even further, give the user a way to configure what channels are shown.
pub async fn new_message(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Extract Packet Fields
    let packetid = packet.id;
    let time = packet.rx_time;
    
    // Decode payload bytes to String
    if let Some(Decoded(data)) = packet.payload_variant {
        let message = match String::from_utf8(data.payload) {
            Ok(msg) => msg,
            Err(_) => {
                error!("Failed to decode message payload as UTF-8. Skipping");
                return;
            },
        };
        // Extract other fields
        let sender = packet.from.to_string();       // Node ID of the sender   
        let destination = packet.to.to_string();    // Node ID of the destination (0 = broadcast)
        let reply_id = data.reply_id;                  // the message of the ID

        let pool: &sqlx::SqlitePool = db;
        
        // Insert into SQLite
         let _ = sqlx::query!(
             r#"
             INSERT INTO Messages (id, sender, destination, time, message, reply_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             "#,
             packetid,
             sender,
             destination,
             time,
             message,
             reply_id
         )
         .execute(pool)
         .await;
     
         debug!("Saved message from {} to {}", sender, destination);
    }
}

/// Reads the POSITION_APP Packet, and updates the Node Location table
pub async fn new_position(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a Position Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);
        let position = Position::decode(buf).unwrap();

        // Convert Positions to something sane
        let latitude = position.latitude_i.unwrap() as f64 * 1e-7;
        let longitude = position.longitude_i.unwrap() as f64 * 1e-7;

        // Insert/Update Nodes table with new data
        let _ = sqlx::query!(
            r#"
            INSERT INTO Node (num, latitude, longitude, altitude, precision_bits)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(num) DO UPDATE SET
                latitude = excluded.latitude,
                longitude = excluded.longitude,
                altitude = excluded.altitude,
                precision_bits = excluded.precision_bits
            "#,
            packet.from,            // Packet from is the 'id'
            latitude,
            longitude,
            position.altitude,
            position.precision_bits
        )
        .execute(db)
        .await;

        // Insert to NodeLocation table
        let _ = sqlx::query!(
            r#"
            INSERT INTO NodeLocation (id, time, latitude, longitude, altitude, precision_bits)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            "#,
            packet.from,            // Packet from is the 'id'
            packet.rx_time,
            latitude,
            longitude,
            position.altitude,
            position.precision_bits
        )
        .execute(db)
        .await;

        debug!("Added Position to DB");
    }
}

/// Reads the TRACEROUTE_APP Packet, and updates the Neighbours table
/// Additionally: Updates the Packets table, Nodes table for 'last heard'
pub async fn new_traceroute(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a RouteDiscovery Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);
        let traceroute = RouteDiscovery::decode(buf).unwrap();

        // Insert forward hops path = [destination] + route + [origin]
        let mut forward_path: Vec<u32> = Vec::with_capacity(traceroute.route.len() + 2);
        forward_path.push(packet.from); // origin
        forward_path.extend(traceroute.route.iter().cloned());
        forward_path.push(packet.to);   // destination

        let forward_edges = forward_path.len().saturating_sub(1);
        let snr_forward_len = traceroute.snr_towards.len();
        let insert_count = std::cmp::min(forward_edges, snr_forward_len);

        for i in 0..insert_count {
            let id = forward_path[i].to_string();
            let neighbour_id = forward_path[i + 1].to_string();
            let snr = traceroute.snr_towards[i] as f64;
            let _ = sqlx::query!(
                r#"
                INSERT INTO NodeNeighbours (id, time, neighbour_id, snr)
                VALUES (?1, ?2, ?3, ?4)
                "#,
                id,
                packet.rx_time,
                neighbour_id,
                snr
            )
            .execute(db)
            .await;
        }

        // Insert backwards hop path = [origin] + route_back + [destination]
        let mut back_path: Vec<u32> = Vec::with_capacity(traceroute.route_back.len() + 2);
        back_path.push(packet.from);
        back_path.extend(traceroute.route_back.iter().cloned());
        back_path.push(packet.to);

        let back_edges = back_path.len().saturating_sub(1);
        let snr_back_len = traceroute.snr_back.len();
        let insert_back_count = std::cmp::min(back_edges, snr_back_len);

        for i in 0..insert_back_count {
            let id = back_path[i].to_string();
            let neighbour_id = back_path[i + 1].to_string();
            let snr = traceroute.snr_back[i] as f64;

            let _ = sqlx::query!(
                r#"
                INSERT INTO NodeNeighbours (id, time, neighbour_id, snr)
                VALUES (?1, ?2, ?3, ?4)
                "#,
                id,
                packet.rx_time,
                neighbour_id,
                snr
            )
            .execute(db)
            .await;
        }
        debug!("Added Neighbours to DB");
    }
}

/// Reads the NEIGHBOURINFO_APP Packet, and updates the Neighbours table
/// Additionally: Updates the Packets table, Nodes table for 'last heard'
pub async fn new_neighbourinfo(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a Position Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);
        let neighbourinfo = NeighborInfo::decode(buf).unwrap();
        debug!("NeighbourInfo Decoded? {:?}", neighbourinfo);
    }
}

/// Reads the MAP_REPORT_APP Packet, and updates the Location table
/// Additionally: Updates the Packets table, Nodes table for 'last heard'
pub async fn new_mapreport(packet: MeshPacket, db: &sqlx::SqlitePool) {
}

/// Reads the TELEMETRY_APP Packet, and updates the NodeTelemetry table
/// Additionally: Updates the Packets table, Nodes table for 'last heard'
pub async fn new_telemetry(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a DeviceMetrics Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);

        // Since TELEMETRY_APP can be 5 different variants.
        match Telemetry::decode(buf) {
            Ok(telemetry) => {
                // Do stuff!
                let node_id = packet.from;
                let time = telemetry.time;

                // Match the variants
                match telemetry.variant {
                    Some(Variant::DeviceMetrics(dev)) => {
                        let battery_level = dev.battery_level;
                        let voltage = dev.voltage;
                        let channel_utilization = dev.channel_utilization;
                        let air_util_tx = dev.air_util_tx;
                        let uptime_seconds = dev.uptime_seconds;

                        // Insert into Nodes table
                        let _ = sqlx::query!(
                            r#"
                            INSERT INTO Node (num, battery_level, voltage, channel_util, airutiltx, uptime)
                            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                            ON CONFLICT(num) DO UPDATE SET
                                battery_level=excluded.battery_level,
                                voltage=excluded.voltage,
                                channel_util=excluded.channel_util,
                                airutiltx=excluded.airutiltx,
                                uptime=excluded.uptime
                            "#,
                            packet.from,
                            battery_level,
                            voltage,
                            channel_utilization,
                            air_util_tx,
                            uptime_seconds
                        )
                        .execute(db)
                        .await;

                        // Insert into NodeTelemetry
                        let _ = sqlx::query!(
                            r#"
                            INSERT INTO NodeTelemetry (id, time, battery_level, voltage, channel_util, airutiltx)
                            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                            "#,
                            packet.from,
                            packet.rx_time,
                            battery_level,
                            voltage,
                            channel_utilization,
                            air_util_tx
                        )
                        .execute(db)
                        .await;

                        debug!("Added DeviceMetrics to DB");
                    }
                    Some(Variant::EnvironmentMetrics(env)) => {
                        // Extract fields
                        let temperature = env.temperature;
                        let relative_humidity = env.relative_humidity;
                        let barometric_pressure = env.barometric_pressure;
                        let gas_resistance = env.gas_resistance;
                        let iaq = env.iaq;
                        let distance = env.distance;
                        let lux = env.lux;
                        let white_lux = env.white_lux;
                        let wind_direction = env.wind_direction;
                        let wind_speed = env.wind_speed;
                        let wind_gust = env.wind_gust;
                        let wind_lull = env.wind_lull;
                        let radiation = env.radiation;
                        let rainfall_1h = env.rainfall_1h;
                        let rainfall_24h = env.rainfall_24h;
                        
                        // Insert into NodeTelemetry
                        let _ = sqlx::query!(
                            r#"
                            INSERT INTO NodeTelemetry (id, time, temperature, relative_humidity, 
                                                     barometric_pressure, gas_resistance, iaq, distance, 
                                                     lux, wind_direction, wind_speed, wind_gust,
                                                     wind_lull, radiation, rainfall_1h, rainfall_24h)
                            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
                            "#,
                            packet.from,
                            packet.rx_time,
                            temperature,
                            relative_humidity,
                            barometric_pressure,
                            gas_resistance,
                            iaq,
                            distance,
                            lux,
                            wind_direction,
                            wind_speed,
                            wind_gust,
                            wind_lull,
                            radiation,
                            rainfall_1h,
                            rainfall_24h
                        )
                        .execute(db)
                        .await;

                        debug!("Added EnvironmentMetrics to DB");
                    }
                    Some(Variant::AirQualityMetrics(aqm)) => {
                        // Extract fields
                        let pm10 = aqm.pm10_standard;
                        let pm25 = aqm.pm25_standard;
                        let pm100 = aqm.pm100_standard;
                        let co2 = aqm.co2;

                        // Insert into NodeTelemetry
                        let _ = sqlx::query!(
                            r#"
                            INSERT INTO NodeTelemetry (id, time, pm10, pm25, pm100, co2)
                            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                            "#,
                            packet.from,
                            packet.rx_time,
                            pm10,
                            pm25,
                            pm100,
                            co2
                        )
                        .execute(db)
                        .await;

                        debug!("Added AirQualityMetrics to DB");
                    }
                    Some(Variant::PowerMetrics(pm)) => {
                        // This should do nothing, I don't think we really need to handle voltage/current for random nodes.
                        // It shouldn't be too hard to add though, lmk if someone wants it.
                    }
                    Some(Variant::LocalStats(ls)) => {
                        // This should do nothing, I don't think these are broadcast over lora.

                    }
                    Some(Variant::HealthMetrics(hm)) => {
                        // I don't think anyone uses this, but fuck it, why not.
                        let heart_bpm = hm.heart_bpm;
                        let sp_o2 = hm.sp_o2;
                        let body_temperature = hm.temperature;
                        
                        // Insert into NodeTelemetry
                        let _ = sqlx::query!(
                            r#"
                            INSERT INTO NodeTelemetry (id, time, heart_bpm, sp_o2, body_temperature)
                            VALUES (?1, ?2, ?3, ?4, ?5)
                            "#,
                            packet.from,
                            packet.rx_time,
                            heart_bpm,
                            sp_o2,
                            body_temperature
                        )
                        .execute(db)
                        .await;

                        debug!("Added HealthMetrics to DB");
                    }
                    None => ()
                }
            }
            Err(e) => {
                error!("Failed to decode Telemetry: {:?}", e);
            }
        }
    }
}

/// This function reads a given nodenum, and returns it's long name
/// If it doesn't have a long name, falls back to the nodenum.
pub async fn get_nodename_from_num(nodenum: i64, db: &sqlx::SqlitePool) -> Option<String> {
    let result = sqlx::query!(
        r#"
        SELECT user_lname
        FROM Node
        WHERE num = ?
        "#,
        nodenum
    )
    .fetch_optional(db)
    .await
    .ok()?; // Return None if query fails entirely (e.g., DB error)

    // If user_lname exists, return it; otherwise fallback to the node number
    Some(match result.and_then(|row| row.user_lname) {
        Some(name) if !name.is_empty() => name,
        _ => nodenum.to_string(),
    })
}