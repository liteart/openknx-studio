# Task-204: Witness a routed WPF availability denial in an owned fixture

| Field | Value |
|---|---|
| Task ID | Task-204 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md), [Task-195](Task-195.md), [Task-201](Task-201.md), [Task-202](Task-202.md) are Done.
[Task-013](Task-013.md) needs to distinguish a denied original UI
request from a direct SDK call. Establish that distinction first with
an owned WPF tree, the real deny-only host proxy and an owned callback
interface. Use the [DCA contract](../docs/DCA-CONTRACT.md),
[menu evidence](../docs/DCA-GROUP-AVAILABILITY.md),
[SDK evidence](../docs/DCA-SDK-ADDRESS.md) and
[Windows build profile](../docs/POC-CLEAN-HOST-CONSTRUCTOR.md#windows-26300-reference-build).
This proof is independent of the Windows network isolation test.

## Acceptance criteria

- [ ] AC-001. In an owned Windows STA test, issue only a
  `RoutedCommand.CanExecute` query on a real WPF child. Observe the
  original route in the owned tree, the selected command handler and
  one typed denial inside that handler. Require a closed lifetime,
  no returned value and no invocation of an execution handler.
- [ ] AC-002. Reject a direct callback as UI evidence, a skipped query,
  unexpected calls and attempts outside the query. Verify the same
  proxy's sticky denial and final counters. Exercise negative cases
  without a bus, external driver, SDK or manufacturer code.
- [ ] AC-003. Build and run on the pinned Windows profile. Retain
  reproducible commands, file identities, positive and negative
  results, a non-success case for an altered observation and original
  entry guard regressions. Keep the existing guest build, launcher
  and production sources unchanged.

## Required checks

Use only reviewed project-owned sources and the pinned framework
dependencies. Reject extra command arguments, timeouts and unforeseen
results. Run the owned test on Windows, the existing host denial tests
and applicable project checks. Do not launch the original experiment,
assign an address, execute a device command, change guest isolation,
or claim original UI routing or hardware results.

## Completion record

Pending.
