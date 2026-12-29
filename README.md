# README

> DO NOT take this for granted. is in development.

Clasify against acoustic events from:
<https://www.youtube.com/@dulevoz>


- Kafka topic: `audio-streams`
- S3 bucket name for audio streams: `audio-streams`
- streamer-to-server chunk duration: 1 second
- S3 `audio-streams` segment duration (for HLS): 6 seconds
- streamer-to-server uses Opus codec, with webm container
- codec used to store streams: Opus codec, fmp4 container
- codec used to server streams to users: Opus codec, fmp4 container
- streamer-to-server packet protocol: `[streamer_id 16 B UUID][session_id 16 B UUID][session_start i64 LE][session_seq u64 LE][start_timestamp i64 LE][WebM bytes]`

```sh
docker compose up --build -d
```

## Versioning

The version of an image is the full git commit hash, so a new commit means a new version. CI publishes images for
the latest commit of each push to `main`, except when the push changes only ignored paths, such as documentation.

Each Rust service is published in two variants:

| Tag                           | Base image           | Status                               |
|-------------------------------|----------------------|--------------------------------------|
| `<rust-service>:<sha>-debian` | `debian:trixie-slim` | Stable                               |
| `<rust-service>:<sha>`        | `debian:trixie-slim` | Stable, same image as `<sha>-debian` |
| `<rust-service>:<sha>-alpine` | `alpine`             | In testing                           |

`frontend` has a single variant, tagged `<sha>`.
