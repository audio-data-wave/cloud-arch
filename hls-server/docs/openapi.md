# hls-server (0.1.0)

**Spec:** OpenAPI 3.1.0

## Table of contents

- [Health](#health)
  - [GET /health/live](#get-healthlive)
  - [GET /health/ready](#get-healthready)
- [HLS](#hls)
  - [GET /streams/{stream_id}/dvr.m3u8](#get-streamsstream_iddvrm3u8)
  - [GET /streams/{stream_id}/live.m3u8](#get-streamsstream_idlivem3u8)
  - [GET /streams/{stream_id}/segments](#get-streamsstream_idsegments)
  - [GET /streams/{stream_id}/{object_name}](#get-streamsstream_idobject_name)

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

## HLS

HLS live/DVR playlists, timelines, and segment streaming

### GET /streams/{stream_id}/dvr.m3u8

`get_dvr_playlist`

**Get DVR HLS playlist**

Generates a VOD M3U8 playlist with EXT-X-ENDLIST for segments overlapping [from, to).

#### Parameters

| Name | In | Type | Required | Constraints | Description |
|---|---|---|---|---|---|
| `stream_id` | path | string (uuid) | yes |  | Target stream UUID |
| `from` | query | integer (int64) | yes |  | Window start timestamp in unix seconds (inclusive) |
| `to` | query | integer (int64) | yes |  | Window end timestamp in unix seconds (exclusive) |

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | Bounded DVR HLS VOD playlist (M3U8) | `text/plain` | string |
| 400 | Invalid time range | `application/json` | `ErrResponse` |
| 404 | No segments found in requested range | `application/json` | `ErrResponse` |
| 500 | Failed to load segments or build playlist | `application/json` | `ErrResponse` |

##### 200 OK – string

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| *(body)* | string | no |  |  |

##### 400 Bad Request – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 404 Not Found – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 500 Internal Server Error – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

### GET /streams/{stream_id}/live.m3u8

`get_live_playlist`

**Get live HLS playlist**

Generates a sliding live M3U8 playlist from the newest indexed segments for the stream.

#### Parameters

| Name | In | Type | Required | Constraints | Description |
|---|---|---|---|---|---|
| `stream_id` | path | string (uuid) | yes |  | Target stream UUID |

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | Live HLS media playlist (M3U8) | `text/plain` | string |
| 404 | No segments found for stream | `application/json` | `ErrResponse` |
| 500 | Failed to load segments or build playlist | `application/json` | `ErrResponse` |

##### 200 OK – string

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| *(body)* | string | no |  |  |

##### 404 Not Found – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 500 Internal Server Error – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

### GET /streams/{stream_id}/segments

`list_stream_segments`

**List stream segments for DVR timeline**

Returns segment timestamps, durations, and discontinuity flags overlapping [from, to).

#### Parameters

| Name | In | Type | Required | Constraints | Description |
|---|---|---|---|---|---|
| `stream_id` | path | string (uuid) | yes |  | Target stream UUID |
| `from` | query | integer (int64) | yes |  | Window start timestamp in unix seconds (inclusive) |
| `to` | query | integer (int64) | yes |  | Window end timestamp in unix seconds (exclusive) |

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | Ordered segment timeline entries | `application/json` | array of `SegmentSummary` |
| 400 | Invalid time range | `application/json` | `ErrResponse` |
| 500 | Failed to query segments | `application/json` | `ErrResponse` |

##### 200 OK – array of `SegmentSummary`

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| *(body)* | array of `SegmentSummary` | no |  |  |
| `[].discontinuity` | boolean | no |  |  |
| `[].duration_ms` | integer (int32) | no |  |  |
| `[].start_ts` | integer (int64) | no |  |  |

##### 400 Bad Request – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 500 Internal Server Error – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

### GET /streams/{stream_id}/{object_name}

`get_stream_object`

**Stream fMP4 segment or init object**

Proxies init-<session_start>.mp4 or <start_ts>.m4s bytes from S3 under stream-<stream_id>/.

#### Parameters

| Name | In | Type | Required | Constraints | Description |
|---|---|---|---|---|---|
| `stream_id` | path | string (uuid) | yes |  | Target stream UUID |
| `object_name` | path | string | yes |  | Init ('init-<ts>.mp4') or media ('<ts>.m4s') filename |

#### Request body

None.

#### Responses

| Status | Description | Content-Type | Schema |
|---|---|---|---|
| 200 | fMP4 init or media segment bytes | `application/octet-stream` | array of integer (int32) |
| 400 | Invalid stream ID or object filename | `application/json` | `ErrResponse` |
| 404 | Segment object not found in S3 | `application/json` | `ErrResponse` |
| 500 | S3 read failure | `application/json` | `ErrResponse` |

##### 200 OK – array of integer (int32)

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| *(body)* | array of integer (int32) | no | each min: 0 |  |

##### 400 Bad Request – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 404 Not Found – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |

##### 500 Internal Server Error – `ErrResponse`

Standard JSON error payload returned on `4xx`/`5xx` failures.

| Field | Type | Optional | Constraints | Description |
|---|---|---|---|---|
| `error` | string | no |  |  |
