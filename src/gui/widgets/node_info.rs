use chrono::DateTime;
use chrono_humanize::HumanTime;
use egui_extras::{Column, TableBuilder};
use longitude::{DistanceUnit, Location};
use meshtastic::protobufs::{channel::Role, HardwareModel, Position};

use crate::{db::Database, CONFIG};

use super::node_list;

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

/// UI Elements for the Node List
pub fn nodeinfo_ui(ui: &mut egui::Ui) {
    // Get nodes from DB
    let mut nodes = Database::read_node_list().expect("Failed to read nodes");
    
    // Sort nodes by `last_heard` in descending order
    nodes.sort_by(|a, b| b.last_heard.cmp(&a.last_heard));
    
    TableBuilder::new(ui)
    // TODO for the table:
    // - Clickable Table Sorting
    // - Add more info
    // - Auto hide/show scrollbar on smaller devices
    // - Add to a panel that we can move around / shitty windowing.
        .column(Column::remainder())            // node id
        .column(Column::remainder().clip(true)) // node name
        .column(Column::remainder())            // snr
        .column(Column::remainder())            // dist
        .column(Column::remainder())            // hops
        .column(Column::remainder().clip(true))            // hw model
        .column(Column::remainder())            // role
        .column(Column::remainder())            // battery
        .column(Column::remainder().clip(true))            // last heard
        .striped(true)
        .header(15.0, |mut header| {
            header.col(|ui| {
                ui.heading("Node ID");
            });
            header.col(|ui| {
                ui.heading("Name");
            });
            header.col(|ui| {
                ui.heading("SNR");
            });
            header.col(|ui| {
            
                // Get distance units
                let unit = match CONFIG.gui.units.as_ref() {
                    "Centimeters" => "cm",
                    "Meters" => "m",
                    "Kilometers" => "km",
                    "Inches" => "in",
                    "Feet" => "ft",
                    "Yards" => "yd",
                    "Miles" => "mi",
                    _ => "km", // Default to km if no match found.
                };
            
                ui.heading(format!("Distance ({})", unit));
            });
            header.col(|ui| {
                ui.heading("Hops Away");
            });
            header.col(|ui| {
                ui.heading("HW Model");
            });
            header.col(|ui| {
                ui.heading("Role");
            });
            header.col(|ui| {
                ui.heading("Battery");
            });
            header.col(|ui| {
                ui.heading("Last Heard");
            });
        })
        .body(|mut body| {
            for node in nodes {
                let user = node.user.unwrap();
                let device = node.device_metrics.unwrap();
                // Convert the last heard to a time, then make it nice to read.
                let now = chrono::Local::now().to_utc();
                let humanised = if node.last_heard == 0 {
                    String::from("Unknown")
                } else {
                    let last_heard = DateTime::from_timestamp(node.last_heard.into(), 0).unwrap();
                    let duration = last_heard - now;
                    HumanTime::from(duration).to_string()
                };
            
                body.row(15.0, |mut row| {
                    row.col(|ui| {
                        ui.label(user.id);
                    });
                    row.col(|ui| {
                        ui.label(format!("{} ({})", user.long_name, user.short_name));
                    });
                    row.col(|ui| {
                        ui.label(node.snr.to_string());
                    });
                    row.col(|ui| {
                        if let Some(distance) = node_list::calc_distance_to_node(node.position.unwrap()) {
                            if distance.is_nan() {
                                ui.label("-");
                            } else {
                                ui.label(format!("{:.2}", distance));
                            }
                        } else {
                            ui.label("-");
                        }
                    });
                    row.col(|ui| {
                        ui.label(node.hops_away.to_string());
                    });
                    row.col(|ui| {
                        // Convert the i32 to a HardwareModel object, then convert to string
                        ui.label(HardwareModel::from_i32(user.hw_model).unwrap_or_default().as_str_name());
                    });
                    row.col(|ui| {
                        // Convert the i32 to a Role object, convert to string.
                        ui.label(Role::from_i32(user.role).unwrap_or_default().as_str_name());
                    });
                    row.col(|ui| {
                        ui.label(device.battery_level.to_string());
                    });
                    row.col(|ui| {
                        ui.label(humanised);
                    });
                });
            }
        });
}