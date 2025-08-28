use chrono::DateTime;
use chrono_humanize::HumanTime;
use egui::Label;
use egui_extras::{Column, TableBuilder};
use log::info;
use longitude::{DistanceUnit, Location};
use meshtastic::{protobufs::{channel::Role, HardwareModel, Position}, types::NodeId};
use meshtastic::protobufs::{Channel, DeviceMetrics, MeshPacket, MyNodeInfo, NodeInfo, User};

use crate::{db::Database, gui::widgets::node_list::calc_distance_to_node, nodes, CONFIG};

// This handles viewing information about a specific node.
// Shows:
// - All the normal info from a node
// - Location History on a map?
// - Recent Messages?
// - Neighbours?
// - Battery Graph
// - Environmental Graph
// - First Seen / Last Heard
// - Distance

/// Thanks to audron:
/// i'd create a struct for each widget, storing it's internal state, then have methods on that for rendering the UI
#[derive(Clone, Default)]
pub struct NodeInfoWidget {
    selected_node: Option<NodeId>
}

impl NodeInfoWidget {
    // Default settings
    pub fn new() -> Self {
        Self::default()
    }

    // Update settings
    pub fn update(&mut self, selected_node: Option<NodeId>) {
        self.selected_node = selected_node;
        // TODO: update nodes here?
    }

    // Render UI
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // Get nodes from DB
        let nodes: Vec<NodeInfo> = Database::read_node_list().expect("Failed to read nodes");
        
        info!("Nodes: {:?}", nodes);
        // Node selection fuckery
        let mut selected_node_name = "No Node Selected".to_string();
        if let Some(selected_id) = self.selected_node {
            if let Some(node) = nodes.clone().iter().find(|n| n.num == selected_id.id()) {
                selected_node_name = format!("Selected Node: {}", node.num);
            }
        }
        // UI Element for Node Selection
        egui::ComboBox::from_label("Select Node")
            .selected_text(selected_node_name)
            .show_ui(ui, |ui| {
                for node in nodes.clone() {
                    ui.selectable_value(&mut self.selected_node, Some(node.num.into()), node.user.clone().unwrap().short_name);
                }
            });

        // Now that we have the right node, lets go through the data and find it!
        if let Some(selected_id) = self.selected_node {
            if let Some(node) = nodes.iter().find(|n| n.num == selected_id.id()) {
                // Found it! Lets display!
                ui.label(format!("Node Name: {}", node.clone().user.unwrap().short_name));
                ui.label(format!("Node ID: {}", node.clone().num));
                // Add more fields as needed
            }
        }
    }
}


/// UI Elements for the Node List
/// selected_node will fallback to the first db entry if None
pub fn nodeinfo_ui(ui: &mut egui::Ui, mut selected_node: Option<NodeId>) {
    // Get nodes from DB
    let nodes: Vec<NodeInfo> = Database::read_node_list().expect("Failed to read nodes");

    info!("Nodes: {:?}", nodes);

    // Fallback to the first node in the db if none is selected. The user can pick it later.
    if selected_node.is_none() {
        selected_node = Some( NodeId::new(nodes.first().clone().unwrap().num));
    }

    // Add a dropdown selector for changing the node
egui::ComboBox::from_label("Selected Node")
    .selected_text(format!("{:?}", selected_node))
    .show_ui(ui, |ui| {
        for node in &nodes {
            if ui.selectable_value(&mut selected_node.unwrap().id(), node.num, format!("{:?}", node.user.clone().unwrap().long_name)).clicked() {
                selected_node = Some( NodeId::new(node.num));
            }
        }
    });

    let s_node = selected_node.unwrap().clone();

    // Iterate through the list until we find the selected node.
    let mut found_selected_node = false;
    for node in &nodes {
        if node.num == selected_node.unwrap().id() {
            // Render Info when found
            ui.label(format!("Node: {:?}", node));
            ui.label(format!("User ID: {}", node.user.clone().unwrap().id));

            // Compute First Heard
            // How will we do this? the database doesn't store first heard. TODO!

            // Compute Last Heard
            let user = node.user.clone().unwrap();
            let device = node.device_metrics.clone().unwrap();
            // Convert the last heard to a time, then make it nice to read.
            let now = chrono::Local::now().to_utc();
            let humanised = if node.last_heard == 0 {
                String::from("Unknown")
            } else {
                let last_heard = DateTime::from_timestamp(node.last_heard.into(), 0).unwrap();
                let duration = last_heard - now;
                HumanTime::from(duration).to_string()
            };
            ui.label(format!("Last Heard: {}", humanised));

            // Find Messages to or from said node
            // TODO: Requires parsing all MeshPackets in the DB
            
            // Find all Battery stats from said node
            // TODO: Requires parsing all MeshPackets in the DB

            // Find all temperature stats from said node
            // TODO: Requires parsing all MeshPackets in the DB

            // Find Location history from said node
            // TODO: Requires parsing all MeshPackets in the DB
            // Perhaps with the 3 above, we parse all packets to or from the node, and then filter depending on the above 4

            // Find distance to node.
            if let Some(distance) = calc_distance_to_node(node.position.clone().unwrap()) {
                if distance.is_nan() {
                    ui.label("-");
                } else {
                    // Get the unit shorthand from the GuiConfig struct
                    let unit_shorthand = CONFIG.gui.get_unit_shorthand().unwrap_or("");
                    ui.label(format!("Distance to Node: {:.2}{}", distance, unit_shorthand));
                }
            } else {
                ui.label("-");
            }

            // Find Direct (radio) Neighbours of said node
            
            found_selected_node = true;
            break;  // Exit loop once the selected node is found
        }
    }

    if !found_selected_node {
        ui.label("Selected node not found.");
    }

}