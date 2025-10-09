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

[I'd recommend mashing your yams! (Check out the egui frontend for this server)](https://git.volkor.me/Volkor/mash)

## What it does (currently)

- Logs meshtastic packets
  - Ignores channels.... sorta. We drop any non-default messages, but save everything else. Should we not save the position data? I'm only really needing this since I want to scrape the NEIGHBOURINFO Packets from my roof node, which doesn't have direct MQTT, so I need to have it broadcast everything on a private channel.
- Saves them to a database
- Supports multiple MQTT nodes feeding in. (will duplicate packets/messages/whatever in db... for now)
  - I haven't actually tested this because a certain someone can't figure out how to connect a node to MQTT.... embarassing.
- [x] Serves the content in the DB as a nice API
  - [x] Node List
  - [x] Node Information

## What it doesn't (currently)
Rough order of how much I want to add support.

- [x] Serves the content in the DB as a nice API
  - [ ] Node Neighbours (rf links between nodes)
  - [ ] Message Log
  - [ ] Live Packet streaming
  - [ ] Node Map data
  - [ ] Something else???

- [ ] Backend API Program
  - [ ] Templating for a cool javashit dashboard
    - I'm not doing this (yet?), I'm focusing on the egui version and will compile to webasm.
    - If some community wants to have a dashboard, with custom whatever, it should* be easy.
- [ ] Serves a nice egui frontend that uses said api.

## Installation

You can install this multiple ways.

### Docker (this does not work yet lol)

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

- Audron - without him babying me through every little rust issue, this wouldn't exist.  
- Current me
- Past me for writing this down
- Future me for finishing the project???
- You for even reading this far.... hell even opening the page.
