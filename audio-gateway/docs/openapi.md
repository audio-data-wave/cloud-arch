# audio-gateway (0.1.0)

**Spec:** OpenAPI 3.1.0

## Table of contents

- [Health](#health)
  - [GET /health/live](#get-healthlive)
  - [GET /health/ready](#get-healthready)
- [Audio Ingest](#audio-ingest)
  - [GET /audio/ingest](#get-audioingest)

## Health

Service health endpoints

### GET /health/live

`health_live`

**Liveness probe**

#### Parameters

None.

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | The process answers HTTP requests | `application/json` | `MsgResponse` |

##### 200 OK – `MsgResponse`

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `msg` | string | no |  |  |

### GET /health/ready

`health_ready`

**Readiness probe**

#### Parameters

None.

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | The service can handle requests | `application/json` | `MsgResponse` |
| 503 | The service is still connecting to its dependencies | `application/json` | `MsgResponse` |

##### 200 OK – `MsgResponse`

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `msg` | string | no |  |  |

##### 503 Service Unavailable – `MsgResponse`

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `msg` | string | no |  |  |

## Audio Ingest

Audio stream ingestion endpoints

### GET /audio/ingest

`audio_ingest_ws`

**Ingest streamer audio packets**

WebSocket endpoint accepting binary frames in `[streamer_id 16 B UUID][session_id 16 B UUID][session_start i64 LE][session_seq u64 LE][start_timestamp i64 LE][WebM bytes]` format and publishing them to Kafka.

#### Parameters

None.

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 101 | Switching Protocols to WebSocket | – | – |

##### 101 Switching Protocols

No body.
