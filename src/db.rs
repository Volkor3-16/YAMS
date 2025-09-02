use bytes::Bytes;
use log::{debug, info, warn};
use meshtastic::protobufs::{Data, DeviceMetrics, NeighborInfo, Position, RouteDiscovery, ServiceEnvelope, User};
use meshtastic::protobufs::{admin_message::PayloadVariant, MeshPacket};
use meshtastic::protobufs::mesh_packet::PayloadVariant::Decoded;
use meshtastic::protobufs::{NodeInfo};
use meshtastic::Message;
use rocket_db_pools::Database;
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

    debug!("Saving updated node info: {:?}", nodeid);

    let _ = sqlx::query!(
        r#"
        INSERT INTO Node (num, first_heard, last_heard)
        VALUES (?1, ?2, ?3)
        ON CONFLICT(num) DO UPDATE SET
            last_heard = excluded.last_heard
        "#,
        nodeid,
        time,
        time
    ).execute(pool).await;

    // What type of Meshtastic packet is this?
    if let Some(Decoded(data)) = packet.payload_variant {
        match data.portnum {
            1 => { // TEXT_MESSAGE_APP
                info!("New TEXT_MESSAGE_APP: {:?}", data);
                new_message(packet_clone, pool).await;
            },
            3 => { // POSITION_APP
                info!("New POSITION_APP: {:?}", data);
                new_position(packet_clone, pool).await;
            },
            4 => { // NODEINFO_APP
                info!("New NODEINFO_APP: {:?}", data);
                new_nodeinfo(packet_clone, pool).await;
            },
            67 => { // TELEMETRY_APP
                info!("New TELEMETRY_APP: {:?}", data);
                new_telemetry(packet_clone, pool).await;
            },
            70 => { // TRACEROUTE_APP
                info!("New TRACEROUTE_APP: {:?}", data);
                new_traceroute(packet_clone, pool).await;
            },
            71 => { // NEIGHBORINFO_APP
                info!("New NEIGHBORINFO_APP: {:?}", data);
            },
            73 => { // MAP_REPORT_APP
                info!("New MAP_REPORT_APP: {:?}", data);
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
        let payload = &data.payload;
        let buf = Bytes::from(data.payload.clone());

        // Lets try decoding again with User instead. lol
        match User::decode(buf) {
            Ok(de) => {
                info!("Protobuf decoded: {:?}",de);
                // Insert / update Node table with only the fields we have
                let sql_result = sqlx::query!(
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
     
         info!("Saved message from {} to {}", sender, destination);
    }
}

/// Reads the POSITION_APP Packet, and updates the Node Location table
pub async fn new_position(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a Position Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);
        let position = Position::decode(buf).unwrap();
        debug!("Position Decoded? {:?}", position.altitude);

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
            packet.id,            // Packet from is the 'id'
            packet.rx_time,
            latitude,
            longitude,
            position.altitude,
            position.precision_bits
        )
        .execute(db)
        .await;
    }
}

/// Reads the TRACEROUTE_APP Packet, and updates the Neighbours table
/// Additionally: Updates the Packets table, Nodes table for 'last heard'
pub async fn new_traceroute(packet: MeshPacket, db: &sqlx::SqlitePool) {
    // Decode payload bytes to a RouteDiscovery Package
    if let Some(Decoded(data)) = packet.payload_variant {
        let buf = Bytes::from(data.payload);
        let traceroute = RouteDiscovery::decode(buf).unwrap();
        debug!("RouteDiscovery Decoded? {:?}", traceroute);

        // Insert forward hops path = [destination] + route + [origin]
        let mut forward_path: Vec<u32> = Vec::with_capacity(traceroute.route.len() + 2);
        forward_path.push(packet.to);
        forward_path.extend(traceroute.route.iter().cloned());
        forward_path.push(packet.from);

        let forward_edges = forward_path.len().saturating_sub(1);
        let snr_forward_len = traceroute.snr_towards.len();
        let insert_count = std::cmp::min(forward_edges, snr_forward_len);

        for i in 0..insert_count {
            let id = forward_path[i].to_string();
            let neighbour_id = forward_path[i + 1].to_string();
            // per Meshtastic: snr values are i32 (scaled by 4 if you want dB). You said don't convert.
            let snr = traceroute.snr_towards[i] as f64;

            debug!("Forward link {} -> {} : SNR {}", id, neighbour_id, snr);

            let _ = sqlx::query!(
                r#"
                INSERT INTO NodeNeigbours (id, time, neighbour_id, snr)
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

            debug!("Back link {} -> {} : SNR {}", id, neighbour_id, snr);

            let _ = sqlx::query!(
                r#"
                INSERT INTO NodeNeigbours (id, time, neighbour_id, snr)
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
        let devicemetrics = DeviceMetrics::decode(buf).unwrap();
        debug!("DeviceMetrics Decoded? {:?}", devicemetrics);
    }
}