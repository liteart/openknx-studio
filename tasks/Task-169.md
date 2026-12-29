# Task-169: Serve one replacement review through the operator browser

| Field | Value |
|---|---|
| Task ID | Task-169 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS loopback and synthetic service |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-168](Task-168.md) are Done.
The [operator channel](../docs/POC-C-DOWNLOAD-PLAN.md#operator-connection-in-the-connected-rehearsal)
and the page are exercised separately. The property browser has no command
to present this replacement. Build a dedicated client in the temporary
proof using the existing Task-153 local transport and private bootstrap.

## Requirements and acceptance

- [ ] AC-001. Build a standalone client with an explicit review command.
  Refuse endpoint, plan and credential arguments. Authenticate the fixed
  service before creating a browser session. Keep the property client
  and installed service unchanged.
- [ ] AC-002. Use the fixed loopback origin, private session, one deadline
  and bounded HTTP requests. Remove the bootstrap before releasing a
  challenge. Forward one exact submission and return only the matching
  recording receipt. A missing receipt leaves the outcome uncertain.
- [ ] AC-003. Test the real HTTP framing and Unix client together against
  temporary software peers. Cover denial, replay, deadline, cleanup and
  an invalid receipt. The normal entry must reject invalid arguments
  before any connection.

## Tests and limits

Run the temporary locked build, offline and connected rehearsals,
simulated page tests, formatting, Clippy, scope and whitespace checks.
No live service, Safari, credential, service installation, hardware or
phase decision. Task-027 retains the actual operator qualification.

## Completion record

Pending.
