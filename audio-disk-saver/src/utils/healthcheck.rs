use std::{
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::Duration,
};

/// Must be shorter than the timeout of the probe that runs the subcommand.
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// Runs `<binary> healthcheck <live|ready>`. Returns the exit code: 0 if the probe succeeds.
pub fn run(probe: Option<&str>, port: u16) -> i32 {
    let path = match probe {
        Some("live") => "/health/live",
        Some("ready") => "/health/ready",
        _ => {
            eprintln!("usage: healthcheck <live|ready>");
            return 2;
        }
    };

    match request_status(path, port) {
        Ok(status_line) if status_line.split_whitespace().nth(1) == Some("200") => 0,
        Ok(status_line) => {
            eprintln!("{path}: {}", status_line.trim());
            1
        }
        Err(err) => {
            eprintln!("{path}: {err}");
            1
        }
    }
}

fn request_status(path: &str, port: u16) -> Result<String, String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream =
        TcpStream::connect_timeout(&addr, PROBE_TIMEOUT).map_err(|err| err.to_string())?;
    stream
        .set_read_timeout(Some(PROBE_TIMEOUT))
        .map_err(|err| err.to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .map_err(|err| err.to_string())?;

    let mut status_line = String::new();
    BufReader::new(stream)
        .read_line(&mut status_line)
        .map_err(|err| err.to_string())?;
    Ok(status_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::health::probe_router;

    #[tokio::test]
    async fn exit_codes_match_the_probes_of_a_service_that_is_not_ready() {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        let app = probe_router(Default::default());
        tokio::spawn(async move { axum::serve(listener, app).await });

        // `run` blocks, so it must not run on the thread that serves the probes
        let codes = tokio::task::spawn_blocking(move || {
            [Some("live"), Some("ready"), None].map(|probe| run(probe, port))
        })
        .await
        .unwrap();
        assert_eq!(codes, [0, 1, 2]);
    }
}
