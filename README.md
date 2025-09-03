```figlet-bloody
▓██   ██▓ ▄▄▄       ███▄ ▄███▓  ██████ 
 ▒██  ██▒▒████▄    ▓██▒▀█▀ ██▒▒██    ▒ 
  ▒██ ██░▒██  ▀█▄  ▓██    ▓██░░ ▓██▄   
  ░ ▐██▓░░██▄▄▄▄██ ▒██    ▒██   ▒   ██▒
  ░ ██▒▓░ ▓█   ▓██▒▒██▒   ░██▒▒██████▒▒
   ██▒▒▒  ▒▒   ▓▒█░░ ▒░   ░  ░▒ ▒▓▒ ▒ ░
 ▓██ ░▒░   ▒   ▒▒ ░░  ░      ░░ ░▒  ░ ░
 ▒ ▒ ░░    ░   ▒   ░      ░   ░  ░  ░  
 ░ ░           ░  ░       ░         ░  
 ░ ░                                   
```

**Y**et **A**nother **M**eshtastic **S**erver

Inspired slightly by [MeshInfo](https://github.com/MeshAddicts/meshinfo), MeshSense, Meshview, Liamcottle's map, and many others.

I was unhappy with all of these in some way. They're really good for getting a awesome overview. but I'm a bit of a whore for nice stats and data.
This project serves as all that + a full historical backend of a meshtastic network.

I originally wrote this to be a full meshtastic client, to control and log one node.
But the much easier solution is to load MQTT messages and parse them for logging. Much easier, and better support for multiple nodes.
And honestly, I just sorta want a 'community dashboard' for my local area.

## What it does (currently)

- Logs meshtastic packets
  - Ignores channels.... sorta. We drop any non-default messages, but save everything else. Should we not save the position data? I'm only really needing this since I want to scrape the NEIGHBOURINFO Packets from my roof node, which doesn't have direct MQTT, so I need to have it broadcast everything on a private channel.
- Saves them to a database

## What it doesn't (currently)
Rough order of how much I want to add support.

- [ ] Supports multiple MQTT nodes feeding in. (will duplicate packets/messages/whatever in db... for now)
- [ ] Backend API Program
  - [ ] Templating for a cool javashit dashboard
    - I'm not doing this though, I'm focusing on the egui version and will compile to webasm.
    - If some community want to have a dashboard, with custom whatever, it should* be easy.
- [ ] Serves a nice egui frontend that uses said api.
- [ ] Node List
  - [ ] Long/Short names (with colour matching the app)
  - [ ] All the other details I guess
  - [ ] Nice relative 'n' minutes ago last heard.
  - [ ] Clickable node name to bring up full node information.
  - [ ] Coloured 24h activity/messages per hour or whatever.

- [ ] Node Information
  - [ ] Map of location history
  - [ ] Map of direct neighbours (obtained with traceroute tracking)
    - [ ] Show live messages & paths/connections (flash on packets)
      - [ ] Can we make a nice heywhatsthat path showing the elevation/line of sight image (stolen from liamcottle's site)
  - [ ] All the cool info that a node usually has
  - [ ] Graphs for all the possible stats (Power/Voltage, Environmental sensors, Neighbours SNR)
  - [ ] Full history of packets from/to specified node
  - [ ] Graphs of packets over time, see how active a node is over a month or whatever.... or see when it goes down/becomes unreachable.
  - [ ] Graphs of 'hops away', how many hops away does a specific (selectable) node hear it?
  - [ ] Track node name changes

- [ ] Node Map
  - [ ] Colour Settings
    - [ ] Colour by Channel
    - [ ] Colour by Last Heard (fade out?)
    - [ ] Colour by activity
    - [ ] Colour by stock meshtastic colour
    - [ ] Colour by MQTT feeder or not
  - [ ] Ability to show node connections (traceroutes/neighbourinfo)
  - [ ] Ability to show sensor data without needing to click on it (weather station overview thing)
  - [ ] Guess location based on neighbours for nodes without GPS?
  - [ ] Use a good map, showing topographical contours and such
  - [ ] Queue up traceroutes on nodes to build up map (requires being able to control a meshtastic node)
    - This adds a LOT of meshspam, so best to have it be careful

- [ ] Mesh Graph (like meshview) to show connections between nodes cleanly.

- [ ] Stats Page
  - [ ] Total Nodes
  - [ ] Total Active Nodes
  - [ ] Total Packets
  - [ ] New Nodes (today/weekly/monthly)
  - [ ] Overall ChUtil/AirUtilTX
  - [ ] MQTT Feeder Nodes
  - [ ] Data sent over LoRA
  - [ ] Packet Type graph
  - [ ] Loudest Nodes
    - [ ] 'top traffic' from meshview, snitch on the bad nodes txing all the time.

- [ ] Live firehose of mesh packets, helpful for debugging.

- [ ] 'Single Node' support, with support for meshtastic's Rust library.
  - [ ] Network
  - [ ] Serial (you could just pipe this to a network. its compatible)
  - [ ] Bluetooth (yikes.)

- [ ] Lets you send messages/packets
- [ ] Authenticated Access
  - Don't show all 'private' messages/locations/whatever until you have proven you're connected to the mesh in reality.
  - Users need to send a 'bot' node a message, which will be read and allows the user to use said code to 'login'
  - This could be cool as shit, but also fucks over anyone who can't contact it but is in the area.
    - Maybe a manual verification, since not everything **has** to be automated

## Installation

You can install this multiple ways.

### Docker

1. use `/docs/docker-compose.yaml`
2. `docker compose up -d` to run it

### Native

1. `git clone`
2. `cargo run`

## Documentation & Support

make a pr for `/docs` or a wiki i guess.

## Contributing

make a pr

## License

AGPL - don't be a dick, keep it open source.

## Credits

Me
Me from the past who wrote this idea down
Me from the future for completing this project (lol)
You, for looking at this
