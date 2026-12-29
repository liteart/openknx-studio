# Task-197: Build and identify the foreground replacement tools from a pinned export

| Field | Value |
|---|---|
| Task ID | Task-197 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged private macOS builds and independent inventory checks |

## Purpose and dependencies

[Task-165](Task-165.md), [Task-172](Task-172.md), [Task-176](Task-176.md), [Task-177](Task-177.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-194](Task-194.md), [Task-196](Task-196.md) are Done.
[Task-027](Task-027.md) needs matching executable identities for
the fixed host, the connection diagnostic, preparation and preview, and
the client that opens the review page and collects the journal over
the authenticated connection. The diagnostic-only
candidate from Task-177 cannot run a device review. Temporary test
outputs have no approved identity for installation.
Read [AGENTS.md](../AGENTS.md), [the host contract](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-foreground-host),
[the earlier candidate](../docs/POC-C-DOWNLOAD-PLAN.md#check-only-candidate-on-macos)
and [the delivery contract](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account).

## Acceptance criteria

- [ ] AC-001. Use the existing connected source assembly with a dedicated
  offline build path. Pin the editor commit and tree, exported local fork,
  lock, features and toolchain. Check the normal dependency graph. Exclude
  the simulator, live inputs, tests and unsupported targets from this build.
- [ ] AC-002. Stage exactly the four required arm64 executables under a
  fresh private name with ad-hoc runtime signatures. Verify their code
  identities, digests and system library linkage. Bind the inputs and
  the private build log to a bounded canonical inventory. Reopen the
  entire set against an independently retained inventory digest.
- [ ] AC-003. Reject bad modes, untrusted metadata, substituted or
  missing members, stale inventory, links, unexpected files and
  collisions. Exercise the checks on an actual new local build and
  disposable altered copies. Preserve the Task-177 checker.

## Required checks

Test build selection and graph refusals, validate a fresh candidate twice
and test rejection on altered copies. Run the existing candidate tests,
connected proof and applicable repository checks. Record exact source and
output identities. No installed endpoint, system directory changes,
passkey, device input, real service or hardware operation is in scope.
An identified local build confers no approval.

## Completion record

Pending.
