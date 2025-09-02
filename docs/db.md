# Tables
You can read most of this in the .sql files, but the comments are here.

Additionally, some columns in the DB are saved in multiple places. For example: 'battery_level' in the node table is also saved in the node_stats table, to help with speed. (we shouldn't need fly through every single node's history to view the latest battery stats.

## Nodes

Represents the latest data of each heard node.

- id - unique macaddr? for each node
- user_id - the typical id
- long_name - Long name lol
- short_name - Short Name lol
- hw_model - Hardware
- is_licensed - is the node HAM run?
- role - what role the node is
- battery_level - battery %
- voltage - battery % but more *raw*
- longitude - bruh you don't need me to explain gps
- latitude
- altitude
- first_heard - When the node was first heard by a collector
- last_heard - When the node was last heard by a collector
- channel_util - how busy the channel is (including 'noise')
- airutiltx - how busy the channel is (excluding noise)
- channel - What channel the node was heard on
- uptime - Time since the node was powered on

## Node Telemetry

This table stores all the historical data for all node telemetry
(battery, channel util, environmentals, )

- id - Unique macaddr for the node
- time - (server) time the telemetry was received.
- battery_level
- voltage
- channel_util
- airutiltx
- uptime is NOT saved here, despite being part of the telemetry, its just a waste of storage, and kinda useless. Give me a usecase and I'll add it though.
- temperature
- relative_humidity
- barometric_pressure
- gas_resistance
- iaq - Air 'Quality', but not Particles, just VOC's
- distance - for radar distance sensors, just in case someone does actually use it
- lux - Ambient Light
- wind_direction - in degrees
- wind_speed - in m/s
- wind_gust - in m/s
- wind_lull - in m/s
- radiation - in µR/h
- rainfall_1h - rain (in mm) from the last hour
- rainfall_24h - rain (in mm) from the last day
- pm10
- pm25
- pm100
- co2
- heart_bpm
- sp_o2 - blood oxygen saturation
- body_temperature - body temperature lol

## Node Location

- id
- time
- longitude
- latitude
- altitude
- precision_bits - accuracy

## Neighbours

This table builds up a list of connections between nodes.
Based on traceroutes (and sometimes neighbourinfo packets) it builds up a N:N connection history. Like the node telemetry table, it stores all previous snr's for graphing.

id - Node ID of parent
time
neighbour_id - the node ID of the neighbour
snr - Signal to Noise ratio

## Messages

This table contains all messages collected.
https://docs.rs/meshtastic/latest/meshtastic/protobufs/struct.Data.html (because i keep getting lost with this url)


- id - message id
- sender - the node sending the message (from in meshtastic terms)
- time
- destination - the node receiving the message (^all for longfast/channel)
- reply_id - if the message is a reply to an existing message, this is where the id of the parent message is.

## Packets

This table contains details on all packets collected.
It does not store the data for all packets, but the general stats for them.

- id - packet id (might be random? autoincrement? use meshtastic packet id?)
- time - time
- sender - who sent it
- destination - who's it going to
- packet_type - what type of packet it is ('portnum' in meshtastic terms.) https://buf.build/meshtastic/protobufs/docs/main:meshtastic#meshtastic.PortNum
- hop_limit - the MAX reach of this packet.