// SPDX-License-Identifier: Apache-2.0
//! Correlation of indicated switch commands and independent feedback only.
//! Sources are unauthenticated indications. No press or physical effect is proved.
use knust::{
    protocol::{GroupAddress, IndividualAddress, dpt::DptType},
    transport::passive_group::{PassiveGroupReport, SelectedSwitchGroups},
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SwitchState {
    Off,
    On,
}

impl SwitchState {
    fn opposite(self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        }
    }
    fn from_value(value: bool) -> Self {
        if value { Self::On } else { Self::Off }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SwitchDeclaration {
    pub(crate) dpt: DptType,
    pub(crate) secure_required: bool,
}

/// All facts are supplied explicitly from a separately verified selection.
/// There are no configured addresses, inferred sources or default state.
#[derive(Clone, Copy)]
pub(crate) struct Selection {
    pub(crate) command_group: GroupAddress,
    pub(crate) feedback_group: GroupAddress,
    pub(crate) command_source: IndividualAddress,
    pub(crate) feedback_source: IndividualAddress,
    pub(crate) command: SwitchDeclaration,
    pub(crate) feedback: SwitchDeclaration,
    pub(crate) starting_state: SwitchState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectionError {
    Groups,
    Sources,
    Declaration,
}

impl SelectionError {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Groups => "switch_correlation.invalid_groups",
            Self::Sources => "switch_correlation.invalid_sources",
            Self::Declaration => "switch_correlation.unsupported_declaration",
        }
    }
    pub(crate) fn english_fallback(self) -> &'static str {
        "Select distinct groups and sources with explicit non-Secure DPT 1.001 declarations."
    }
}

/// Opaque validated expectation, consumed by one assessment.
pub(crate) struct Expected {
    selection: Selection,
    groups: SelectedSwitchGroups,
}

impl Expected {
    pub(crate) fn new(selection: Selection) -> Result<Self, SelectionError> {
        let groups = SelectedSwitchGroups::new([selection.command_group, selection.feedback_group])
            .map_err(|_| SelectionError::Groups)?;
        if selection.command_source == selection.feedback_source
            || selection.command_source.raw() == 0
            || selection.feedback_source.raw() == 0
        {
            return Err(SelectionError::Sources);
        }
        for declaration in [selection.command, selection.feedback] {
            if declaration.dpt != DptType::Switch || declaration.secure_required {
                return Err(SelectionError::Declaration);
            }
        }
        Ok(Self { selection, groups })
    }

    pub(crate) fn groups(&self) -> SelectedSwitchGroups {
        self.groups
    }

    pub(crate) fn assess(self, report: PassiveGroupReport) -> Result<Correlated, Inconclusive> {
        // The receiver suppresses identical tunnel retransmissions. Medium
        // repetitions remain events and cannot be discarded by this policy.
        self.assess_events(
            report.observation().is_ok(),
            report.gateway_close().is_ok(),
            report.events().iter().map(|event| {
                let write = event.write();
                Event {
                    source: write.source(),
                    group: write.group(),
                    state: SwitchState::from_value(write.value()),
                    repeated: write.repeated_on_medium(),
                    at: event.relative_time(),
                }
            }),
        )
    }

    fn assess_events(
        self,
        complete: bool,
        closed: bool,
        events: impl IntoIterator<Item = Event>,
    ) -> Result<Correlated, Inconclusive> {
        if !complete {
            return Err(Inconclusive::IncompleteObservation);
        }
        if !closed {
            return Err(Inconclusive::GatewayClose);
        }
        let mut events = events.into_iter();
        let mut next = || events.next().ok_or(Inconclusive::EventCount);
        let events_four = [next()?, next()?, next()?, next()?];
        if events.next().is_some() {
            return Err(Inconclusive::EventCount);
        }
        for (index, event) in events_four.iter().enumerate() {
            let (group, source) = if index % 2 == 0 {
                (self.selection.command_group, self.selection.command_source)
            } else {
                (
                    self.selection.feedback_group,
                    self.selection.feedback_source,
                )
            };
            if event.group != group || event.source != source {
                return Err(Inconclusive::SourceOrGroup);
            }
        }
        if events_four.iter().any(|event| event.repeated) {
            return Err(Inconclusive::MediumRepetition);
        }
        if events_four.windows(2).any(|pair| pair[0].at >= pair[1].at) {
            return Err(Inconclusive::Order);
        }
        for (index, event) in events_four.iter().enumerate() {
            let expected = if index < 2 {
                self.selection.starting_state.opposite()
            } else {
                self.selection.starting_state
            };
            if event.state != expected {
                return Err(Inconclusive::State);
            }
        }
        Ok(Correlated {
            transitions: [
                Transition {
                    state: events_four[0].state,
                    command_at: events_four[0].at,
                    feedback_at: events_four[1].at,
                },
                Transition {
                    state: events_four[2].state,
                    command_at: events_four[2].at,
                    feedback_at: events_four[3].at,
                },
            ],
        })
    }
}

// A private policy view, never a constructor for public transport evidence.
#[derive(Clone, Copy)]
struct Event {
    source: IndividualAddress,
    group: GroupAddress,
    state: SwitchState,
    repeated: bool,
    at: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Inconclusive {
    IncompleteObservation,
    GatewayClose,
    EventCount,
    SourceOrGroup,
    MediumRepetition,
    Order,
    State,
}

impl Inconclusive {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::IncompleteObservation => "switch_correlation.incomplete_observation",
            Self::GatewayClose => "switch_correlation.gateway_close_unconfirmed",
            Self::EventCount => "switch_correlation.event_count",
            Self::SourceOrGroup => "switch_correlation.unexpected_source_or_group",
            Self::MediumRepetition => "switch_correlation.medium_repetition",
            Self::Order => "switch_correlation.ambiguous_order",
            Self::State => "switch_correlation.unexpected_state",
        }
    }
    pub(crate) fn english_fallback(self) -> &'static str {
        "The indicated commands and feedback do not establish the selected two transitions."
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Transition {
    state: SwitchState,
    command_at: Duration,
    feedback_at: Duration,
}

impl Transition {
    pub(crate) fn state(&self) -> SwitchState {
        self.state
    }
    pub(crate) fn command_at(&self) -> Duration {
        self.command_at
    }
    pub(crate) fn feedback_at(&self) -> Duration {
        self.feedback_at
    }
}

/// Indicated timing and state only. Contains no raw addresses or success claim.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Correlated {
    transitions: [Transition; 2],
}

impl Correlated {
    pub(crate) fn transitions(&self) -> &[Transition; 2] {
        &self.transitions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(starting_state: SwitchState) -> Selection {
        Selection {
            command_group: GroupAddress::try_new(1, 2, 3).unwrap(),
            feedback_group: GroupAddress::try_new(1, 2, 4).unwrap(),
            command_source: IndividualAddress::try_new(1, 1, 1).unwrap(),
            feedback_source: IndividualAddress::try_new(1, 1, 2).unwrap(),
            command: SwitchDeclaration {
                dpt: DptType::Switch,
                secure_required: false,
            },
            feedback: SwitchDeclaration {
                dpt: DptType::Switch,
                secure_required: false,
            },
            starting_state,
        }
    }

    // Synthetic private policy inputs only. No PassiveGroupReport is fabricated.
    fn events(selection: Selection) -> [Event; 4] {
        std::array::from_fn(|index| Event {
            group: if index % 2 == 0 {
                selection.command_group
            } else {
                selection.feedback_group
            },
            source: if index % 2 == 0 {
                selection.command_source
            } else {
                selection.feedback_source
            },
            state: if index < 2 {
                selection.starting_state.opposite()
            } else {
                selection.starting_state
            },
            repeated: false,
            at: Duration::from_millis(index as u64 * 10),
        })
    }

    #[test]
    fn pure_both_starting_states_return_typed_opposite_transitions_and_exact_times() {
        for initial in [SwitchState::Off, SwitchState::On] {
            let selected = selection(initial);
            let expected = Expected::new(selected).unwrap();
            assert_eq!(
                expected.groups().groups(),
                [selected.command_group, selected.feedback_group]
            );
            let result = expected
                .assess_events(true, true, events(selected))
                .unwrap();
            let [outward, returned] = result.transitions();
            assert_eq!(outward.state(), initial.opposite());
            assert_eq!(returned.state(), initial);
            assert_eq!(outward.command_at(), Duration::ZERO);
            assert_eq!(outward.feedback_at(), Duration::from_millis(10));
            assert_eq!(returned.command_at(), Duration::from_millis(20));
            assert_eq!(returned.feedback_at(), Duration::from_millis(30));
        }
    }

    #[test]
    fn pure_invalid_selections_never_create_expectations() {
        for (case, error) in [
            (0, SelectionError::Groups),
            (1, SelectionError::Groups),
            (2, SelectionError::Sources),
            (3, SelectionError::Sources),
            (4, SelectionError::Sources),
            (5, SelectionError::Declaration),
            (6, SelectionError::Declaration),
            (7, SelectionError::Declaration),
            (8, SelectionError::Declaration),
        ] {
            let mut selected = selection(SwitchState::Off);
            match case {
                0 => selected.feedback_group = selected.command_group,
                1 => selected.command_group = GroupAddress::try_new(0, 0, 0).unwrap(),
                2 => selected.feedback_source = selected.command_source,
                3 => selected.command_source = IndividualAddress::from_raw(0),
                4 => selected.feedback_source = IndividualAddress::from_raw(0),
                5 => selected.command.secure_required = true,
                6 => selected.feedback.secure_required = true,
                7 => selected.command.dpt = DptType::Bool,
                8 => selected.feedback.dpt = DptType::Bool,
                _ => unreachable!(),
            }
            assert_eq!(Expected::new(selected).err(), Some(error));
            assert!(!error.key().is_empty());
            assert!(!error.english_fallback().is_empty());
        }
    }

    #[test]
    fn pure_incomplete_observation_or_failed_close_blocks_even_complete_pairs() {
        let selected = selection(SwitchState::Off);
        for (complete, closed, error) in [
            (false, true, Inconclusive::IncompleteObservation),
            (false, false, Inconclusive::IncompleteObservation),
            (true, false, Inconclusive::GatewayClose),
        ] {
            assert_eq!(
                Expected::new(selected)
                    .unwrap()
                    .assess_events(complete, closed, events(selected)),
                Err(error)
            );
        }
    }

    #[test]
    fn pure_missing_or_extra_events_are_inconclusive() {
        let selected = selection(SwitchState::Off);
        let inputs = events(selected);
        for count in 0..=3 {
            assert_eq!(
                Expected::new(selected).unwrap().assess_events(
                    true,
                    true,
                    inputs[..count].iter().copied()
                ),
                Err(Inconclusive::EventCount)
            );
        }
        assert_eq!(
            Expected::new(selected).unwrap().assess_events(
                true,
                true,
                inputs.into_iter().chain([inputs[3]])
            ),
            Err(Inconclusive::EventCount)
        );
    }

    #[test]
    fn pure_each_unexpected_source_group_or_medium_repeat_is_inconclusive() {
        let selected = selection(SwitchState::On);
        for index in 0..4 {
            for kind in 0..4 {
                let mut inputs = events(selected);
                let error = match kind {
                    0 => {
                        inputs[index].source = IndividualAddress::try_new(1, 1, 3).unwrap();
                        Inconclusive::SourceOrGroup
                    }
                    1 => {
                        inputs[index].group = GroupAddress::try_new(1, 2, 5).unwrap();
                        Inconclusive::SourceOrGroup
                    }
                    2 => {
                        inputs[index].group = if index % 2 == 0 {
                            selected.feedback_group
                        } else {
                            selected.command_group
                        };
                        Inconclusive::SourceOrGroup
                    }
                    3 => {
                        inputs[index].repeated = true;
                        Inconclusive::MediumRepetition
                    }
                    _ => unreachable!(),
                };
                assert_eq!(
                    Expected::new(selected)
                        .unwrap()
                        .assess_events(true, true, inputs),
                    Err(error)
                );
            }
        }
    }

    #[test]
    fn pure_equal_or_reversed_times_and_wrong_states_are_inconclusive() {
        for initial in [SwitchState::Off, SwitchState::On] {
            let selected = selection(initial);
            for index in 1..4 {
                for time in [
                    Duration::ZERO,
                    Duration::from_millis((index as u64 - 1) * 10),
                ] {
                    let mut inputs = events(selected);
                    inputs[index].at = time;
                    assert_eq!(
                        Expected::new(selected)
                            .unwrap()
                            .assess_events(true, true, inputs),
                        Err(Inconclusive::Order)
                    );
                }
            }
            for index in 0..4 {
                let mut inputs = events(selected);
                inputs[index].state = inputs[index].state.opposite();
                assert_eq!(
                    Expected::new(selected)
                        .unwrap()
                        .assess_events(true, true, inputs),
                    Err(Inconclusive::State)
                );
            }
        }
        for error in [
            Inconclusive::IncompleteObservation,
            Inconclusive::GatewayClose,
            Inconclusive::EventCount,
            Inconclusive::SourceOrGroup,
            Inconclusive::MediumRepetition,
            Inconclusive::Order,
            Inconclusive::State,
        ] {
            assert!(!error.key().is_empty());
            assert!(!error.english_fallback().is_empty());
        }
    }
}
