// SPDX-License-Identifier: Apache-2.0
//! Fixed modes for the one-use foreground connection test.
use crate::operator_browser::review_client::connection_probe;
use std::{
    ffi::OsString,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Arguments,
    Host,
    Operator,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResultKind {
    InputsChecked,
    Connection {
        correlation: String,
        proposal_sha256: String,
    },
}

pub fn run(args: Vec<OsString>) -> Result<ResultKind, Failure> {
    let started = Instant::now();
    let [arg] = args.as_slice() else {
        return Err(Failure::Arguments);
    };
    let proof = if arg == "--check-replacement" {
        super::replacement_host::run(args).map_err(|_| Failure::Host)?;
        return Ok(ResultKind::InputsChecked);
    } else if arg == "--serve-connection-check" {
        #[cfg(not(test))]
        {
            let deadline = started
                .checked_add(Duration::from_secs(30))
                .ok_or(Failure::Host)?;
            super::review_endpoint::probe_installed(Default::default(), deadline)
                .map_err(|_| Failure::Host)?
        }
        #[cfg(test)]
        return Err(Failure::Host);
    } else if arg == "--check-operator-connection" {
        let deadline = started
            .checked_add(Duration::from_secs(5))
            .ok_or(Failure::Operator)?;
        connection_probe::check(deadline).map_err(|_| Failure::Operator)?
    } else {
        return Err(Failure::Arguments);
    };
    Ok(ResultKind::Connection {
        correlation: proof.correlation,
        proposal_sha256: proof.proposal_sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    #[test]
    fn replacement_connection_requires_exactly_one_supported_mode() {
        for args in [
            vec![],
            vec![OsString::from_vec(vec![0xff])],
            vec![
                "--check-operator-connection".into(),
                "--serve-connection-check".into(),
            ],
            vec!["--serve-connection-check".into(), "path".into()],
            vec!["--check-replacement".into(), "--other".into()],
            vec!["--check-operator-connection=other".into()],
            vec!["--begin-replacement".into()],
        ] {
            assert_eq!(run(args), Err(Failure::Arguments));
        }
    }
}
