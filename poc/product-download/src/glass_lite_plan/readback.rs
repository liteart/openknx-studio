//! Offline comparison of caller-supplied observations. This module performs no
//! reads and cannot establish the provenance, freshness or physical origin of
//! evidence. Matching bytes do not prove a download, restart or group effect.

use super::{Reviewed, Step, Target};
use sha2::{Digest, Sha256};

const SPANS: [(u16, usize); 5] = [
    (0x4000, 1),
    (0x4003, 2),
    (0x4201, 3),
    (0x4400, 364),
    (0x456c, 498),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackLoadState {
    Loaded,
    Unloaded,
    Loading,
    Unknown,
}

/// One complete sparse span. Bytes and target identity are intentionally absent
/// from Debug output. No span includes the unknown gap at 4001–4002.
#[derive(Clone, Copy)]
pub struct ReadbackSpan<'a> {
    pub address: u16,
    pub data: &'a [u8],
}

/// Independently obtained evidence, in fixed object/span order. Callers must
/// retain provenance separately; a simulator observation is only simulation.
pub struct Readback<'a> {
    pub target: Target,
    /// Objects 1, 2 and 3 respectively. Unknown is incomplete evidence.
    pub load_states: [ReadbackLoadState; 3],
    pub spans: &'a [ReadbackSpan<'a>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackStage {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackOutcome {
    DifferentBefore,
    AlreadyMatchingBefore,
    MatchingAfter,
    MismatchAfter,
}
impl ReadbackOutcome {
    pub fn key(self) -> &'static str {
        match self {
            Self::DifferentBefore => "download_readback.different_before",
            Self::AlreadyMatchingBefore => "download_readback.already_matching_before",
            Self::MatchingAfter => "download_readback.matching_after",
            Self::MismatchAfter => "download_readback.mismatch_after",
        }
    }
    pub fn english_fallback(self) -> &'static str {
        match self {
            Self::DifferentBefore => {
                "The supplied starting evidence differs from the planned result."
            }
            Self::AlreadyMatchingBefore => {
                "The supplied starting evidence already matches the planned result."
            }
            Self::MatchingAfter => {
                "The supplied final evidence matches the planned identity, load states and sparse bytes."
            }
            Self::MismatchAfter => "The supplied final evidence differs from the planned result.",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackMismatch {
    LoadState {
        object: u8,
        observed: ReadbackLoadState,
    },
    Memory {
        address: u16,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReadbackComparison {
    /// Separate binding to the full reviewed intent, including identity.
    pub plan_sha256: String,
    /// Hashes cover sparse bytes only, with the framing documented below.
    pub planned_image_sha256: String,
    pub observed_image_sha256: String,
    pub outcome: ReadbackOutcome,
    /// States take precedence over memory, then ascending object/address order.
    pub first_mismatch: Option<ReadbackMismatch>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackError {
    Identity,
    IncompleteLoadState,
    SpanLayout,
    PlanLayout,
}
impl ReadbackError {
    pub fn key(self) -> &'static str {
        match self {
            Self::Identity => "download_readback.identity_mismatch",
            Self::IncompleteLoadState => "download_readback.incomplete_load_state",
            Self::SpanLayout => "download_readback.invalid_spans",
            Self::PlanLayout => "download_readback.invalid_plan_spans",
        }
    }
    pub fn english_fallback(self) -> &'static str {
        match self {
            Self::Identity => "The supplied readback identity differs from the reviewed target.",
            Self::IncompleteLoadState => "A required load state is unknown.",
            Self::SpanLayout => {
                "Readback requires exactly five complete sparse spans in the planned order."
            }
            Self::PlanLayout => "The reviewed plan does not contain the qualified sparse image.",
        }
    }
}
impl std::fmt::Display for ReadbackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.key(), self.english_fallback())
    }
}
impl std::error::Error for ReadbackError {}

/// SHA-256 framing v1: ASCII `glass_lite_sparse_image.v1` plus NUL, followed
/// by five records: address (u16 big-endian), length (u16 big-endian), bytes.
/// This is a local evidence format, not a protocol encoding. Load states and
/// identity are compared separately; neither is part of this image hash.
fn image_hash(spans: &[ReadbackSpan<'_>]) -> String {
    let mut digest = Sha256::new();
    digest.update(b"glass_lite_sparse_image.v1\0");
    for (span, (address, length)) in spans.iter().zip(SPANS) {
        digest.update(address.to_be_bytes());
        digest.update((length as u16).to_be_bytes());
        digest.update(span.data);
    }
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn sparse_spans(planned: &[Vec<u8>; 5]) -> [ReadbackSpan<'_>; 5] {
    std::array::from_fn(|i| ReadbackSpan {
        address: SPANS[i].0,
        data: &planned[i],
    })
}

impl Reviewed<'_> {
    fn planned_bytes(&self) -> Result<[Vec<u8>; 5], ReadbackError> {
        // Plan is immutable and normally constructed by build(). Enforce the
        // exact bounded image again rather than accepting a future plan shape.
        if self.0.steps.len() != 54 {
            return Err(ReadbackError::PlanLayout);
        }
        let mut writes = self.0.steps.iter().filter_map(|step| match step {
            Step::Memory { address, data } => Some((*address, data.as_slice())),
            _ => None,
        });
        let mut planned: [Vec<u8>; 5] = std::array::from_fn(|_| Vec::new());
        for (bytes, (start, length)) in planned.iter_mut().zip(SPANS) {
            while bytes.len() < length {
                let (address, data) = writes.next().ok_or(ReadbackError::PlanLayout)?;
                if address != start + bytes.len() as u16
                    || data.is_empty()
                    || data.len() > super::BLOCK
                    || data.len() > length - bytes.len()
                {
                    return Err(ReadbackError::PlanLayout);
                }
                bytes.extend_from_slice(data);
            }
        }
        if writes.next().is_some() {
            return Err(ReadbackError::PlanLayout);
        }
        Ok(planned)
    }

    /// Reconstruct the same sparse digest for checking a prior writer
    /// observation before contacting the target. This performs no I/O.
    pub fn planned_image_sha256(&self) -> Result<String, ReadbackError> {
        Ok(image_hash(&sparse_spans(&self.planned_bytes()?)))
    }

    /// Compare all 868 selected bytes and three load states without I/O.
    /// `Before` and `After` label caller-supplied evidence, not elapsed time.
    /// No result grants permission or establishes physical device success.
    pub fn compare_readback(
        &self,
        stage: ReadbackStage,
        observed: &Readback<'_>,
    ) -> Result<ReadbackComparison, ReadbackError> {
        if observed.target.validate().is_err() || observed.target != self.0.target {
            return Err(ReadbackError::Identity);
        }
        if observed.load_states.contains(&ReadbackLoadState::Unknown) {
            return Err(ReadbackError::IncompleteLoadState);
        }
        if observed.spans.len() != SPANS.len()
            || observed
                .spans
                .iter()
                .zip(SPANS)
                .any(|(span, (address, length))| {
                    span.address != address || span.data.len() != length
                })
        {
            return Err(ReadbackError::SpanLayout);
        }
        let planned = self.planned_bytes()?;
        let planned_spans = sparse_spans(&planned);
        let state_mismatch = observed
            .load_states
            .iter()
            .enumerate()
            .find_map(|(i, &state)| {
                (state != ReadbackLoadState::Loaded).then_some(ReadbackMismatch::LoadState {
                    object: i as u8 + 1,
                    observed: state,
                })
            });
        let memory_mismatch =
            planned_spans
                .iter()
                .zip(observed.spans)
                .find_map(|(expected, actual)| {
                    expected
                        .data
                        .iter()
                        .zip(actual.data)
                        .position(|(a, b)| a != b)
                        .map(|offset| ReadbackMismatch::Memory {
                            address: expected.address + offset as u16,
                        })
                });
        let first_mismatch = state_mismatch.or(memory_mismatch);
        let outcome = match (stage, first_mismatch.is_some()) {
            (ReadbackStage::Before, true) => ReadbackOutcome::DifferentBefore,
            (ReadbackStage::Before, false) => ReadbackOutcome::AlreadyMatchingBefore,
            (ReadbackStage::After, true) => ReadbackOutcome::MismatchAfter,
            (ReadbackStage::After, false) => ReadbackOutcome::MatchingAfter,
        };
        Ok(ReadbackComparison {
            plan_sha256: self.0.digest.clone(),
            planned_image_sha256: image_hash(&planned_spans),
            observed_image_sha256: image_hash(observed.spans),
            outcome,
            first_mismatch,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_comparison_covers_all_bytes_states_and_sparse_boundaries() {
        let target = Target {
            address: 0x1101,
            serial: [0, 0x83, 1, 2, 3, 4],
            mask: 0x0705,
            application: super::super::APPLICATION,
            secure_required: false,
        };
        let mut steps = Vec::new();
        for (address, length) in SPANS {
            super::super::append_blocks(&mut steps, address, &vec![0xa5; length]).unwrap();
        }
        while steps.len() < 54 {
            steps.push(Step::CheckPostconditions);
        }
        let plan = super::super::Plan {
            startup_seconds: 3,
            target,
            group: knust::protocol::GroupAddress::try_new(1, 2, 3).unwrap(),
            steps,
            preview: String::new(),
            digest: "synthetic".into(),
        };
        let reviewed = plan.review("synthetic").unwrap();
        let mut data: [Vec<u8>; 5] = std::array::from_fn(|i| vec![0xa5; SPANS[i].1]);
        let compare = |data: &[Vec<u8>; 5], stage, states| {
            let spans: [_; 5] = std::array::from_fn(|i| ReadbackSpan {
                address: SPANS[i].0,
                data: &data[i],
            });
            reviewed
                .compare_readback(
                    stage,
                    &Readback {
                        target,
                        load_states: states,
                        spans: &spans,
                    },
                )
                .unwrap()
        };
        let loaded = [ReadbackLoadState::Loaded; 3];
        assert_eq!(
            reviewed.planned_image_sha256().unwrap(),
            compare(&data, ReadbackStage::After, loaded).observed_image_sha256
        );
        assert_eq!(
            compare(&data, ReadbackStage::Before, loaded).outcome,
            ReadbackOutcome::AlreadyMatchingBefore
        );
        assert_eq!(
            compare(&data, ReadbackStage::After, loaded).outcome,
            ReadbackOutcome::MatchingAfter
        );
        for i in 0..5 {
            for offset in 0..SPANS[i].1 {
                data[i][offset] ^= 1;
                let result = compare(&data, ReadbackStage::After, loaded);
                assert_eq!(result.outcome, ReadbackOutcome::MismatchAfter);
                assert_eq!(
                    result.first_mismatch,
                    Some(ReadbackMismatch::Memory {
                        address: SPANS[i].0 + offset as u16
                    })
                );
                assert_ne!(result.planned_image_sha256, result.observed_image_sha256);
                assert_eq!(
                    compare(&data, ReadbackStage::Before, loaded).outcome,
                    ReadbackOutcome::DifferentBefore
                );
                data[i][offset] ^= 1;
            }
        }
        for i in 0..3 {
            for state in [ReadbackLoadState::Unloaded, ReadbackLoadState::Loading] {
                let mut states = loaded;
                states[i] = state;
                let result = compare(&data, ReadbackStage::After, states);
                assert_eq!(result.outcome, ReadbackOutcome::MismatchAfter);
                assert_eq!(
                    result.first_mismatch,
                    Some(ReadbackMismatch::LoadState {
                        object: i as u8 + 1,
                        observed: state
                    })
                );
                assert_eq!(result.planned_image_sha256, result.observed_image_sha256);
            }
        }
    }
}
