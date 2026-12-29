# Task-200: Prepare an additive local installer for the three replacement commands

| Field | Value |
|---|---|
| Task ID | Task-200 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Build and expand an unprivileged macOS review package without installing it |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md) are Done.
[Task-027](Task-027.md) needs the identified foreground service at
its fixed path and two separate offline administrator commands.
The existing installer components target different names. Read
[AGENTS.md](../AGENTS.md), [the installation policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md),
[the foreground inventory](../docs/POC-C-DOWNLOAD-PLAN.md#local-foreground-candidate),
[placement](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [diagnostic preservation](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).

## Acceptance criteria

- [ ] AC-001. Restrict preflight to one new component with exactly
  three fixed, absent helper paths. Keep the existing parent directory
  checks, installed property service and prior package modes unchanged.
  Build the offline placement, preservation and preflight commands
  from a pinned source tree, toolchain, dependency inputs and normal
  build graph without a product, peer, credential or device run.
- [ ] AC-002. Use a private fresh directory. Recheck all Task-197
  tools against the independently retained inventory. Preserve the
  foreground image and code identity byte for byte. Build a local
  package with the three new helper leaves, a read-only preinstall
  check and no other operation, daemon, automatic launch or user data.
- [ ] AC-003. Independently reopen the exact package, verify its digest,
  distribution, component policy, ownership and modes, payload, scripts,
  architecture, code signatures and links against fixed expectations
  and retained pins. Report exact hashes and limits for a human review.
  Refuse altered or incomplete artifacts and never install anything.

## Required checks

Test preflight selections and conflicts, wrong build inputs, command
and graph mutations, output collision and altered inventory or package.
Produce a real disposable local package, inspect its expanded contents,
reopen it against the retained digest and compare the exact foreground
bytes before and after packaging. Run the existing package, broker,
offline and project checks. An administrator's installation, credential
entry, any installed action, real diagnostic and device test remain
separate and require owner coordination.

## Completion record

Pending.
