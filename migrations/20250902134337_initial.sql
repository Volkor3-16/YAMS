-- Stores the latest node info for each node.
CREATE TABLE Node (
    num INTEGER PRIMARY KEY,
    user_id TEXT,
    user_lname TEXT,
    user_sname TEXT,
    hw_model INTEGER,
    is_licensed INTEGER,
    role INTEGER,
    battery_level INTEGER,
    voltage REAL,
    latitude REAL,
    longitude REAL,
    altitude INTEGER,
    precision_bits INTEGER,
    first_heard INTEGER,
    last_heard INTEGER,
    channel_util REAL,
    airutiltx REAL,
    channel INTEGER,
    uptime INTEGER
);

-- Stores the historical data for all node telemtry
CREATE TABLE NodeTelemetry (
    id INTEGER NOT NULL,
    time INTEGER NOT NULL,
    battery_level INTEGER,
    voltage REAL,
    channel_util REAL,
    airutiltx REAL,
    temperature REAL,
    relative_humidity REAL,
    barometric_pressure REAL,
    gas_resistance REAL,
    iaq INTEGER,
    distance REAL,
    lux REAL,
    wind_direction REAL,
    wind_speed REAL,
    wind_gust REAL,
    wind_lull REAL,
    radiation REAL,
    rainfall_1h REAL,
    rainfall_24h REAL,
    pm10 REAL,
    pm25 REAL,
    pm100 REAL,
    co2 REAL,
    heart_bpm INTEGER,
    sp_o2 REAL,
    body_temperature REAL
);

-- Stores the historical data for all node locations
CREATE TABLE NodeLocation (
    id TEXT NOT NULL,
    time INTEGER NOT NULL,
    longitude REAL NOT NULL,
    latitude REAL NOT NULL,
    altitude INTEGER,
    precision_bits INTEGER 
);

-- Stores the Neighbour/routing connections for all nodes
CREATE TABLE NodeNeighbours (
    id INTEGER NOT NULL,
    time INTEGER NOT NULL,
    neighbour_id INTEGER NOT NULL,
    snr REAL NOT NULL
);

-- Stores the Messages collected
CREATE TABLE Messages (
    id INTEGER NOT NULL,
    sender INTEGER NOT NULL,
    destination INTEGER NOT NULL,
    time INTEGER NOT NULL,
    message TEXT NOT NULL,
    reply_id INTEGER
);

-- Stores the metadata about all packets collected
CREATE TABLE Packets (
    id INTEGER NOT NULL,
    time INTEGER NOT NULL,
    sender INTEGER NOT NULL,
    destination INTEGER NOT NULL,
    packet_type INTEGER NOT NULL,
    hop_limit INTEGER NOT NULL
);