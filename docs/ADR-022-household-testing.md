# ADR-022 — Household installation as a test environment

## Status and approval

Accepted by Simon on 2026-12-29 for every project phase and hardware test.
Applies to R-022 through R-024, the hardware inventory, all task records
and qualification gates. This supersedes earlier location restrictions.

## Context and decision

The owner has a working household installation and can restore the selected
office switch through ETS. The owner explicitly made that installation
eligible for all tests. No test, report, acceptance criterion or release
gate requires a separate bench, line, supply, gateway, network or spare
device. A supported dedicated setup remains optional. References to a lab,
bench or lab grant throughout the backlog include the household installation
and the corresponding operator approval.

This includes management, addressing, application downloads, original DCA
operations, DALI and firmware tests. Apply the same evidence criteria to
each environment. Review historical hardware evidence on its merits,
preserving its date, provenance and limits. Never relabel a simulator run
as hardware or infer that a prior grant is reusable.

## Alternatives and consequences

A one-device exception would leave the original obstacle in later tasks.
The owner chose a project-wide rule. On a shared installation, group traffic,
discovery, addressing or gateway actions may affect other devices. Record
the affected scope and coordinate exclusive commissioning access. If the
intended effects cannot be bounded to the approved scope, stop and resolve
that uncertainty. The location itself is never a blocker.

The environment decision grants no additional target or action. Existing
device-specific authorization applies to the selected office switch only.
Keep exact-plan approval, identity checks, write limits, recovery, cleanup
and quarantine on uncertainty. Ordinary tests stay offline. Offline DCA
tests must still deny and observe bus access. Windows process containment,
ETS independence and the prohibition on unmediated vendor access remain.

## Validation and rollout

Use the [hardware record](TEST-STRATEGY.md) and the updated
[inventory](REFERENCE-INPUTS.md). Replace the former location key with
`test-environment`. Validate that the household entry is accepted while
missing device and grant records still fail their own checks. The scope
checker pins this policy. Reassess PoC B before proceeding to PoC C.
The existing phase dependencies and human gate decisions remain in force.
