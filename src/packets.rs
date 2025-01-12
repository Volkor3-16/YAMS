use from_radio::PayloadVariant;
use meshtastic::protobufs::*;
use tracing::{debug, error};

/// Parses all incoming packets, handing them out to the correct handler.
pub fn parse(message: &FromRadio) -> bool {
    debug!("Parsing Message from radio");

    // Handle all types of messages from the radio here.
    match message.payload_variant {
        // A normal message
        Some(PayloadVariant::Packet(ref packet)) => {
            parse_packet(packet);
        },
        // Information about the local node
        Some(PayloadVariant::MyInfo(ref info)) => {
            parse_myinfo(info);
        },
        // Information about a remote node
        Some(PayloadVariant::NodeInfo(ref node_info)) => {
            parse_nodeinfo(node_info);
        },
        // Information about the local node's config
        Some(PayloadVariant::Config(ref config)) => {
            parse_config(config);
        },
        // Information about the local node's module config
        Some(PayloadVariant::ModuleConfig(ref module_config)) => {
            parse_module_config(module_config);
        },
        // Information about one of the 8 channels in (potential) use.
        Some(PayloadVariant::Channel(ref channel_info)) => {
            parse_channel_info(channel_info);
        },
        // Information about the queue (messages to send soon)
        Some(PayloadVariant::QueueStatus(ref queue_status)) => {
            parse_queue_info(queue_status);
        },

        // Unhandled or empty packet
        _ => {
            error!("Unhandled Packet: {:?}", message);
        }
    }

    // Return success
    true
}

fn parse_packet(packet: &MeshPacket) {
    // Handle packet data
    todo!()
}

fn parse_myinfo(packet: &MyNodeInfo) {
    // Check the last MyNodeInfo packet from the DB. If it's different, save it.
    todo!()
}

fn parse_nodeinfo(node_info: &NodeInfo) {
    // Handle NodeInfo data
    todo!()
}

fn parse_config(config: &Config) {
    // Handle Config data
    todo!()
}

fn parse_module_config(module_config: &ModuleConfig) {
    // Handle ModuleConfig data
    todo!()
}

fn parse_channel_info(channel_info: &Channel) {
    // Handle ChannelInfo data
    todo!()
}

fn parse_queue_info(queue_info: &QueueStatus) {
    // Handle QueueInfo data
    todo!()
}