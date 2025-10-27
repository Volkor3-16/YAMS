# API Documentation

This hopes to document all API Interactions that are available in YAMS.
All times are unixtime

## Nodes - `/api/nodes`

Returns a JSON string of all nodes.
Well not all nodes. If we haven't heard from them in `n` months, they won't show up here.
That said, the below individual query should still work.

## Node - `/api/nodes/<nodeid>`

Returns all information about a singular node

## Node Neighbours `/api/nodes/<nodeid>/neighbours

Returns all the neighbours of a single node.
Useful for showing neighbours on a map, and showing connections between the two.

## Messages - `/api/messages`

By default, it returns the first message seen, up to message 500.

If you want more than that.... you use the cursor.

`/api/messages?after=500`
This returns 500 more messages, starting from message 501.


## Map - `/api/map`

Returns all information needed to show nodes on a map

- Node name
- Location
- Neighbours
- Last heard (for colouring)

## Node Neighbours - `/api/nodeneighbours`

Returns all the (latest, unique) neighbour links for all nodes. This is used for making a node graph.

- Node ID
- Neighbour ID
- Time
- SNR


## Packets by Time - `/api/packets`

This returns all information about packets, in a raw-ish format.

The main two being the sender, packet type, and time. which we use for graphing packets and sorting by either packet type or sender.

Returns 500 packets by default, use on the cursor to get more!

`/api/packets?after=500`
This returns 500 more packets, starting from message 501.


## Live Packetstream - `/api/live`

This returns a live feed of all packets rx'd. Typically called a `firehose`
No filters, no modification, no logging, just straight from MQTT to here.
Planning on using SSE since chatgpt said that's the best/easiest

