# Task-211: Build and verify one additive package for the expired failure archive

| Field | Value |
|---|---|
| Task ID | Task-211 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged build, package and independent inspection |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md), [Task-210](Task-210.md) are Done.
[Task-027](Task-027.md) needs the one offline preservation command
for the [expired failure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-failed-connection-attempt).
The three helpers supplied by [the previous package](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-and-reopen-the-local-installation-package)
must stay unchanged. Follow [AGENTS.md](../AGENTS.md) and the
[installation policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
This task covers a private candidate for human review only.

## Acceptance criteria

- [ ] AC-001. Add one preflight selection for the sole new destination
  `/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire`.
  Require the established parent protections and refuse any existing
  leaf. Build only the offline preservation command and read-only
  preflight from a pinned source tree, dependency graph and toolchain.
  Keep the connected and original administration builds separate.
- [ ] AC-002. Produce a fresh private local package and inventory.
  Include only this helper, the exact preinstall and its checker.
  No other helper, daemon, launch, postinstall, private fixture,
  credential, incident record or device operation is part of the
  package. Keep prior tools and output intact.
- [ ] AC-003. Reopen the package using an independently retained
  digest. Verify component policy, installation location, ownership,
  modes, raw archive contents, expanded bytes, signatures, architecture
  and linked libraries. Keep the package, build and executable digests
  and explicit limitations for owner review.

## Required tests and limits

Exercise rejected arguments and destination conflicts, build-mode
exclusion, altered graph and command selections, output collisions,
malformed or changed package contents and inventory. Verify a real
disposable package on arm64 macOS and independently inspect the result.
Check the previous installation candidate against its original pins.
Run applicable broker, packaging, proof and project regressions.
Record commands, source commits, hashes, test outcomes and review.

Do not install or run a privileged action, change the original
deployment, probe a real endpoint or access a device. The owner
opens an approved candidate and handles OS authentication separately.
Archive execution, fresh placement and any physical action each
remain subject to their own requirements. This task cannot change
the status of Task-027 or the phase gate.
