// SPDX-License-Identifier: Apache-2.0
//! Temporary one-review operator client. No enrollment, service installation
//! or adapter. Only the fixed authenticated service can select the review.
use super::{
    ADDRESS, Error, LIFETIME, SecRandom, TcpListener,
    bootstrap::Bootstrap,
    http, remaining,
    review_bridge::{Bridge, Delivery},
    review_client::Client,
};
use std::{
    ffi::OsString,
    time::{Duration, Instant},
};

pub(super) fn run(arguments: Vec<OsString>) -> Result<(), Error> {
    // Reject every alternate endpoint, plan, credential and extra argument
    // before a connection, listener, bootstrap file or browser is created.
    if !matches!(arguments.as_slice(), [argument] if argument == "--review") {
        return Err(Error::Arguments);
    }
    let deadline = Instant::now().checked_add(LIFETIME).ok_or(Error::Timeout)?;
    let (client, ready) = Client::connect(deadline)?;
    present(client, ready)
}

pub(super) fn present(client: Client, ready: Vec<u8>) -> Result<(), Error> {
    let deadline = client.deadline();
    let listener = TcpListener::bind(ADDRESS).map_err(|_| Error::EndpointUnavailable)?;
    let mut random = [0; 32];
    SecRandom::default()
        .copy_bytes(&mut random)
        .map_err(|_| Error::RandomUnavailable)?;
    let secret: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let bridge = Bridge::new(ready, secret.clone(), deadline)?;
    let bootstrap = Bootstrap::create(&secret)?;
    remaining(deadline)?;
    bootstrap.open_safari()?;
    serve(listener, client, bridge, bootstrap, deadline)
}

fn deny(stream: &mut super::TcpStream, deadline: Instant) {
    let _ = http::reply(
        stream,
        403,
        "text/plain",
        b"replacement_browser.request_denied: Request denied",
        deadline,
    );
}

fn serve(
    listener: TcpListener,
    client: Client,
    mut bridge: Bridge,
    bootstrap: Bootstrap,
    deadline: Instant,
) -> Result<(), Error> {
    listener.set_nonblocking(true).map_err(|_| Error::Io)?;
    // All exits drop the single client and bootstrap guards. No receipt,
    // failure or disconnect restarts a service or browser session.
    for _ in 0..64 {
        let mut stream = loop {
            remaining(deadline)?;
            match listener.accept() {
                Ok((stream, peer)) if peer.ip().is_loopback() => break stream,
                Ok(_) => return Err(Error::Denied),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(remaining(deadline)?.min(Duration::from_millis(10)));
                }
                Err(_) => return Err(Error::Io),
            }
        };
        let request_deadline = deadline.min(Instant::now() + Duration::from_secs(2));
        let request = match http::read_request(&mut stream, request_deadline) {
            Ok(request) => request,
            Err(_) => {
                deny(&mut stream, request_deadline);
                continue;
            }
        };
        match bridge.route(&request) {
            Ok(Delivery::Page(body)) => {
                http::reply(&mut stream, 200, "text/html", body, request_deadline)?;
            }
            Ok(Delivery::Script(body)) => {
                http::reply(&mut stream, 200, "text/javascript", body, request_deadline)?;
            }
            Ok(Delivery::Ceremony(body)) => {
                // Removal is mandatory before even the challenge's HTTP header.
                bootstrap.remove_file()?;
                http::reply(
                    &mut stream,
                    200,
                    "application/json",
                    &body,
                    request_deadline,
                )?;
            }
            Ok(Delivery::Submit(body)) => {
                // Consumes the sole client. Only its matching receipt can be
                // relayed. A failed exchange closes HTTP without confirmation.
                let receipt = client.finish(body)?;
                http::reply(&mut stream, 200, "application/json", &receipt, deadline)?;
                return Ok(());
            }
            Err(_) => deny(&mut stream, request_deadline),
        }
    }
    Err(Error::Denied)
}

#[cfg(test)]
mod argument_tests {
    use super::*;

    #[test]
    fn replacement_review_rejects_arguments_before_connecting() {
        for arguments in [
            vec![],
            vec!["--assert"],
            vec!["--review", "--endpoint", "/tmp/s"],
            vec!["--review", "--plan", "plan.json"],
            vec!["--review", "--credential", "credential.json"],
            vec!["--review", "--review"],
        ] {
            assert_eq!(
                run(arguments.into_iter().map(OsString::from).collect()),
                Err(Error::Arguments)
            );
        }
    }
}
