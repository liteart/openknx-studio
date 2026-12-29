// SPDX-License-Identifier: Apache-2.0
//! Dedicated one-shot request routing for the temporary replacement view.
//! The host must provide the private bootstrap and authenticated service
//! connection. Reuse the Task-153 origin, session and HTTP framing rules.
use super::{Error, MAX_COMMAND, MAX_FRAME, http, unique_json};
use std::time::Instant;

pub(super) enum Delivery<'a> {
    Page(&'static [u8]),
    Script(&'static [u8]),
    Ceremony(Vec<u8>),
    Submit(&'a [u8]),
}

enum State {
    Ready(Vec<u8>),
    Viewed,
    Closed,
}

pub(super) struct Bridge {
    state: State,
    secret: String,
    deadline: Instant,
}

// The envelope types the expected receipt. The page separately
// checks purpose, displayed record and digests before user action.
#[derive(Clone, Copy)]
pub(super) enum Purpose {
    Rehearsal,
    Device,
}

impl Purpose {
    pub(super) fn from_ready(message: &serde_json::Value) -> Result<Self, Error> {
        if message["physical_authorization"] != false {
            return Err(Error::InvalidReply);
        }
        match (message["schema"].as_u64(), message["status"].as_str()) {
            (Some(1), Some("replacement_ready")) => Ok(Self::Rehearsal),
            (Some(2), Some("device_replacement_ready")) => Ok(Self::Device),
            _ => Err(Error::InvalidReply),
        }
    }

    pub(super) fn receipt(self, digest: &str) -> serde_json::Value {
        let (schema, status) = match self {
            Self::Rehearsal => (1, "replacement_recorded"),
            Self::Device => (2, "device_replacement_recorded"),
        };
        serde_json::json!({"schema":schema, "status":status, "proposal_digest":digest})
    }
}

impl Bridge {
    pub(super) fn new(ready: Vec<u8>, secret: String, deadline: Instant) -> Result<Self, Error> {
        if ready.len() > MAX_FRAME
            || secret.len() != 64
            || !secret
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::InvalidReply);
        }
        let message: serde_json::Value = unique_json(&ready).map_err(|_| Error::InvalidReply)?;
        Purpose::from_ready(&message)?;
        Ok(Self {
            state: State::Ready(ready),
            secret,
            deadline,
        })
    }

    pub(super) fn route<'a>(&mut self, request: &'a http::Request) -> Result<Delivery<'a>, Error> {
        if Instant::now() >= self.deadline || matches!(self.state, State::Closed) {
            self.state = State::Closed;
            return Err(Error::Denied);
        }
        match http::classify(request, &self.secret)? {
            http::Action::Page => Ok(Delivery::Page(include_bytes!("review.html"))),
            http::Action::Script => Ok(Delivery::Script(include_bytes!("review.js"))),
            http::Action::Ready if matches!(self.state, State::Ready(_)) => {
                let State::Ready(bytes) = std::mem::replace(&mut self.state, State::Viewed) else {
                    return Err(Error::Denied);
                };
                Ok(Delivery::Ceremony(bytes))
            }
            http::Action::Finish if matches!(self.state, State::Viewed) => {
                self.state = State::Closed;
                if request.body.is_empty() || request.body.len() > MAX_COMMAND {
                    return Err(Error::InvalidHttp);
                }
                // Forward exactly the original body. The consuming Rust verifier
                // rejects duplicate keys, extra fields and invalid credentials.
                Ok(Delivery::Submit(&request.body))
            }
            _ => Err(Error::Denied),
        }
    }
}

#[cfg(test)]
pub(crate) fn exercise(ready: &[u8], run: impl FnOnce(&[u8]) -> Vec<u8>) -> Vec<u8> {
    use std::time::Duration;
    let secret = "a".repeat(64);
    let mut request = http::Request {
        method: "GET".into(),
        path: "/".into(),
        headers: [("host".into(), "localhost:15300".into())].into(),
        body: vec![],
    };
    let bridge = |deadline| Bridge::new(ready.to_vec(), secret.clone(), deadline).unwrap();
    assert!(bridge(Instant::now()).route(&request).is_err());
    let mut browser = bridge(Instant::now() + Duration::from_secs(30));
    assert!(
        matches!(browser.route(&request), Ok(Delivery::Page(bytes)) if bytes == include_bytes!("review.html"))
    );
    request.path = "/browser.js".into();
    assert!(
        matches!(browser.route(&request), Ok(Delivery::Script(bytes)) if bytes == include_bytes!("review.js"))
    );
    request.method = "POST".into();
    request.path = "/ceremony".into();
    request.body = b"{}".to_vec();
    request
        .headers
        .insert("content-type".into(), "application/json".into());
    request
        .headers
        .insert("origin".into(), super::ORIGIN.into());
    assert!(browser.route(&request).is_err());
    request
        .headers
        .insert("x-openknx-session".into(), secret.clone());
    request.headers.insert("origin".into(), "null".into());
    assert!(browser.route(&request).is_err());
    request
        .headers
        .insert("origin".into(), super::ORIGIN.into());
    request.path = "/finish".into();
    assert!(browser.route(&request).is_err());
    request.path = "/ceremony".into();
    let Ok(Delivery::Ceremony(bytes)) = browser.route(&request) else {
        panic!("expected a private review")
    };
    assert!(browser.route(&request).is_err());
    request.body = run(&bytes);
    request.path = "/finish".into();
    let Ok(Delivery::Submit(body)) = browser.route(&request) else {
        panic!("expected one submission")
    };
    assert!(browser.route(&request).is_err());
    body.to_vec()
}
