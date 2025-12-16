# Digital Twin Sensor Simulator

A Rust-based simulator for generating realistic sensor data streams with fault injection capabilities and InfluxDB persistence.

## Features

- **Sensor Simulation**: Generate realistic time-series data for multiple sensor types (temperature, pressure, vibration, digital I/O, humidity, flow rate)
- **Fault Injection**: Inject scenarios like spikes, drifts, stuck-at faults, dropouts, and toggle storms
- **InfluxDB Integration**: Persist all sensor readings and events to InfluxDB 2.x
- **MQTT Integration**: Publish telemetry to MQTT broker and subscribe to control topics
- **OPC UA Server**: Expose sensor values and simulation control as OPC UA nodes
- **React Frontend**: Modern web UI for monitoring and controlling the simulation
- **Multi-tenancy**: Support multiple tenants with API key authentication and tenant-scoped data
- **Real-time Updates**: Server-Sent Events (SSE) for live sensor updates
- **RESTful API**: Full HTTP API for sensors, simulation control, and scenarios

## Architecture

The following diagram shows how data flows through the system when the simulation is running:

```mermaid
flowchart TB
    subgraph Simulation["🔄 Simulation Tick (every 1s)"]
        GEN[Generate Sensor Values]
        EFFECT[Apply Scenario Effects]
    end

    subgraph Storage["💾 Always Active"]
        INFLUX[(InfluxDB)]
        CACHE[In-Memory Cache]
    end

    subgraph Streaming["📡 Always Active"]
        SSE[SSE Stream]
        HTTP[REST API]
    end

    subgraph Optional["⚡ Optional - Depends on Config"]
        subgraph MQTT_Block["MQTT Broker"]
            MQTT_PUB[MQTT Publisher]
            MQTT_SUB[MQTT Subscriber]
            MOSQUITTO{{Mosquitto}}
        end
        subgraph OPCUA_Block["OPC UA Server"]
            OPCUA_PUB[OPC UA Publisher]
            OPCUA_NODES[Node Registry]
        end
    end

    subgraph External["🌐 External Consumers"]
        SCADA[SCADA/HMI]
        IOT[IoT Gateway]
        DASHBOARD[External Dashboard]
        HISTORIAN[Industrial Historian]
    end

    GEN --> EFFECT
    EFFECT --> INFLUX
    EFFECT --> CACHE
    EFFECT --> SSE
    CACHE --> HTTP

    EFFECT -.->|"if MQTT_URL set"| MQTT_PUB
    MQTT_PUB --> MOSQUITTO
    MOSQUITTO --> IOT
    MOSQUITTO --> DASHBOARD
    MQTT_SUB --> MOSQUITTO

    EFFECT -.->|"if OPCUA_ENDPOINT set"| OPCUA_PUB
    OPCUA_PUB --> OPCUA_NODES
    OPCUA_NODES --> SCADA
    OPCUA_NODES --> HISTORIAN

    style Simulation fill:#4a9eff,color:#fff
    style Storage fill:#22c55e,color:#fff
    style Streaming fill:#22c55e,color:#fff
    style Optional fill:#f59e0b,color:#fff
    style External fill:#6366f1,color:#fff
```

### Protocol Use Cases

| Protocol | Typical Consumer | Strength |
|----------|-----------------|----------|
| **HTTP/SSE** | Web frontend, REST clients | Simple, browser-native |
| **MQTT** | Cloud platforms, IoT gateways, modern analytics | Lightweight, pub/sub, works over unreliable networks |
| **OPC UA** | SCADA, MES, historians, industrial HMIs | Industry-standard, rich data model, built-in security |

## Quick Start

### Prerequisites

- Rust 1.70+ (stable)
- Node.js 18+ (for frontend)
- Docker and Docker Compose
- curl or Postman (for testing)

### Option 1: Docker Compose (Recommended)

```bash
cd digital-twin-simulator
docker-compose up -d
```

This starts:
- **Backend** on http://localhost:3000
- **Frontend** on http://localhost:5173
- **InfluxDB** on http://localhost:8086
- **MQTT** (Mosquitto) on localhost:1883

### Option 2: Development Mode

```bash
# Terminal 1: Start dependencies
docker-compose up -d influxdb mosquitto

# Terminal 2: Start backend
cargo run --release

# Terminal 3: Start frontend
cd frontend
npm install
npm run dev
```

### 3. Access the UI

Open http://localhost:5173 in your browser to access the Digital Twin Simulator dashboard.

### 4. Test the API

```bash
# Health check
curl http://localhost:3000/api/health

# List sensors (with API key)
curl -H "X-API-Key: dev-api-key" http://localhost:3000/api/sensors

# Start simulation
curl -X POST -H "X-API-Key: dev-api-key" http://localhost:3000/api/sim/start

# Get simulation status
curl -H "X-API-Key: dev-api-key" http://localhost:3000/api/sim/status

# Get latest sensor values
curl -H "X-API-Key: dev-api-key" http://localhost:3000/api/sensors

# Start a spike scenario
curl -X POST -H "X-API-Key: dev-api-key" \
  -H "Content-Type: application/json" \
  -d '{"scenario_type":"spike","targets":{"type":"by_sensor_ids","sensor_ids":["temp-001"]},"params":{"delta":25.0},"duration_ms":30000}' \
  http://localhost:3000/api/scenarios/start

# Stop simulation
curl -X POST -H "X-API-Key: dev-api-key" http://localhost:3000/api/sim/stop
```

## API Reference

### Health

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |

### Sensors

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/sensors` | List all sensors with latest values |
| GET | `/api/sensors/{sensor_id}` | Get sensor details |
| GET | `/api/sensors/{sensor_id}/latest` | Get latest value for a sensor |
| GET | `/api/sensors/{sensor_id}/series?range=15m&interval=5s` | Get time series data |

### Simulation Control

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/sim/start` | Start the simulation |
| POST | `/api/sim/stop` | Stop the simulation |
| GET | `/api/sim/status` | Get simulation status |

### Scenarios

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/scenarios` | List available scenario types |
| POST | `/api/scenarios/start` | Start a scenario |
| POST | `/api/scenarios/stop` | Stop a running scenario |
| GET | `/api/scenarios/running` | List running scenarios |

### Real-time Updates

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/stream/latest` | SSE stream for sensor updates |

### OPC UA

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/opcua/status` | Get OPC UA server status |
| GET | `/api/opcua/nodes` | List OPC UA nodes for tenant |
| GET | `/api/opcua/values` | Get all OPC UA sensor values |

## Frontend

The React frontend provides a modern web UI for monitoring and controlling the digital twin simulation.

### Features

- **Dashboard**: Overview of sensors, simulation status, and active scenarios
- **Sensors**: Browse all sensors, view real-time values, and chart historical data
- **Scenarios**: Start/stop fault injection scenarios with visual target selection
- **Control**: Start/stop simulation, configure API key

### Development

```bash
cd frontend
npm install
npm run dev
```

The frontend runs on http://localhost:5173 and proxies API requests to http://localhost:3000.

### Build for Production

```bash
cd frontend
npm run build
```

Static files are output to `frontend/dist/`.

## Scenario Types

### Spike
Sudden increase/decrease for numeric sensors.

```json
{
  "scenario_type": "spike",
  "targets": { "type": "by_sensor_ids", "sensor_ids": ["temp-001"] },
  "params": { "delta": 25.0 },
  "duration_ms": 60000
}
```

### Drift
Gradual trend change over time.

```json
{
  "scenario_type": "drift",
  "targets": { "type": "by_sensor_type", "sensor_type": "temperature" },
  "params": { "rate_per_second": 0.5, "max_drift": 20.0 },
  "duration_ms": 120000
}
```

### Stuck At
Sensor stops changing (stuck at last or specified value).

```json
{
  "scenario_type": "stuck_at",
  "targets": { "type": "by_sensor_ids", "sensor_ids": ["pres-001"] },
  "params": { "value": 500.0 },
  "duration_ms": 60000
}
```

### Dropout
Missing data for a period.

```json
{
  "scenario_type": "dropout",
  "targets": { "type": "all" },
  "params": { "probability": 1.0 },
  "duration_ms": 30000
}
```

### Digital Toggle Storm
Rapid toggling for digital sensors.

```json
{
  "scenario_type": "digital_toggle_storm",
  "targets": { "type": "by_sensor_type", "sensor_type": "digital_io" },
  "params": { "frequency_multiplier": 10.0 },
  "duration_ms": 30000
}
```

## Target Types

- `by_sensor_ids`: Target specific sensors `{"type": "by_sensor_ids", "sensor_ids": ["s-001", "s-002"]}`
- `by_sensor_type`: Target all sensors of a type `{"type": "by_sensor_type", "sensor_type": "temperature"}`
- `all`: Target all sensors `{"type": "all"}`

## Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `HOST` | `0.0.0.0` | Server host |
| `PORT` | `3000` | Server port |
| `INFLUX_URL` | `http://localhost:8086` | InfluxDB URL |
| `INFLUX_TOKEN` | (required) | InfluxDB API token |
| `INFLUX_ORG` | `digital-twin` | InfluxDB organization |
| `INFLUX_BUCKET` | `sensor_data` | InfluxDB bucket |
| `SIM_TICK_MS` | `1000` | Simulation tick interval (ms) |
| `SENSORS_CONFIG` | `config/sensors.json` | Sensor definitions file |
| `TENANTS_CONFIG` | `config/tenants.json` | Tenant configuration file |
| `API_KEY` | - | Default API key |
| `DEFAULT_TENANT_ID` | `default` | Default tenant ID |
| `MQTT_URL` | - | MQTT broker URL (e.g., `mqtt://localhost:1883`) |
| `MQTT_USERNAME` | - | MQTT username (optional) |
| `MQTT_PASSWORD` | - | MQTT password (optional) |
| `MQTT_BASE_TOPIC` | `dtwin` | Base topic prefix for MQTT messages |
| `OPCUA_ENDPOINT` | - | OPC UA server endpoint (e.g., `opc.tcp://0.0.0.0:4840`) |
| `OPCUA_USERNAME` | - | OPC UA username (optional) |
| `OPCUA_PASSWORD` | - | OPC UA password (optional) |

### Sensor Configuration

Sensors are defined in `config/sensors.json`. Each sensor has:

```json
{
  "sensor_id": "temp-001",
  "name": "Reactor Temperature",
  "sensor_type": "temperature",
  "unit": "C",
  "baseline": { "center": 75.0, "min": 20.0, "max": 150.0 },
  "noise": { "std_dev": 2.0, "random_walk_factor": 0.1 },
  "site": "plant-a",
  "area": "reactor-1"
}
```

### Tenant Configuration

Tenants and API keys are defined in `config/tenants.json`:

```json
{
  "api_keys": [
    { "api_key": "dev-api-key", "tenant_id": "default", "role": "admin" }
  ],
  "tenants": {
    "default": {
      "tenant_id": "default",
      "name": "Default Tenant",
      "simulation_enabled": true,
      "max_sensors": 1000
    }
  }
}
```

## InfluxDB Schema

### Sensor Readings

- **Measurement:** `sensor_readings`
- **Tags:** `tenant_id`, `sensor_id`, `sensor_type`, `unit`, `site`, `area`
- **Fields:** `value_f64` (numeric), `value_bool` (digital), `quality`

### Simulation Events

- **Measurement:** `sim_events`
- **Tags:** `tenant_id`, `event_type`, `scenario_id`, `sensor_id`
- **Fields:** `message`, `severity`, `payload_json`

## MQTT Integration

When `MQTT_URL` is configured, the simulator publishes sensor telemetry and events to MQTT and subscribes to control topics.

### Topic Structure

| Topic Pattern | Direction | Description |
|---------------|-----------|-------------|
| `dtwin/{tenant_id}/sensors/{sensor_id}/telemetry` | Publish | Sensor readings (QoS 0) |
| `dtwin/{tenant_id}/events` | Publish | Simulation events (QoS 1) |
| `dtwin/{tenant_id}/control/sim` | Subscribe | Simulation control commands |
| `dtwin/{tenant_id}/control/scenario` | Subscribe | Scenario control commands |

### Telemetry Payload (JSON)

```json
{
  "timestamp": "2025-01-01T00:00:00Z",
  "sensor_id": "temp-001",
  "sensor_type": "temperature",
  "value_f64": 75.5,
  "quality": 0,
  "unit": "C",
  "scenario_context": "scenario_active"
}
```

### Control Messages

**Start simulation:**
```json
{"action": "start"}
```

**Stop simulation:**
```json
{"action": "stop"}
```

**Start scenario:**
```json
{
  "action": "start",
  "scenario_id": "spike",
  "targets": {"type": "by_sensor_ids", "sensor_ids": ["temp-001"]},
  "params": {"delta": 25.0},
  "duration_ms": 60000
}
```

**Stop scenario:**
```json
{"action": "stop", "instance_id": "optional-instance-id"}
```

### Testing MQTT

```bash
# Start Mosquitto broker
docker-compose up -d mosquitto

# Subscribe to all telemetry (in another terminal)
mosquitto_sub -h localhost -t "dtwin/#" -v

# Publish control message to start simulation
mosquitto_pub -h localhost -t "dtwin/default/control/sim" -m '{"action":"start"}'
```

## OPC UA Integration

When `OPCUA_ENDPOINT` is configured, the simulator exposes sensor values and simulation control as OPC UA nodes.

### Node Structure

```
Tenants/
  {tenant_id}/
    Sensors/
      {sensor_id}/
        Value       - Current sensor value (read)
        Quality     - Quality indicator (read)
        Type        - Sensor type (read)
        Unit        - Unit of measurement (read)
    Simulation/
      Running       - Simulation running state (read)
```

### Node IDs

Node IDs follow the pattern:
- `ns=2;s=Tenants/{tenant_id}/Sensors/{sensor_id}/Value`
- `ns=2;s=Tenants/{tenant_id}/Simulation/Running`

### Configuration

```bash
# Enable OPC UA server
OPCUA_ENDPOINT=opc.tcp://0.0.0.0:4840

# Optional: Set credentials
OPCUA_USERNAME=user
OPCUA_PASSWORD=password
```

## Development

```bash
# Run in development mode
RUST_LOG=debug cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Check linting
cargo clippy
```

## License

MIT
