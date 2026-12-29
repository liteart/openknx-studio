# Task-183: Bind the operator review to a physical replacement

| Field | Value |
|---|---|
| Task ID | Task-183 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download and temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline private compiler and software-authenticator tests |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-166](Task-166.md), [Task-168](Task-168.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-176](Task-176.md), [Task-181](Task-181.md) are Done.
The current replacement page embeds a preview marked offline only.
The connected rehearsal requires a simulator response. Neither can
describe a real operation. Keep historical preview and proposal digests
reproducible. Make the purpose and consequence of an operator action
explicit in a separate digest before adding a physical dispatcher.

Read [the compiler and protected selection contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and [Task-027](Task-027.md). This is a
PoC review change. No gate, real key, installation, device contact,
new protocol implementation or permission to write is included.

## Acceptance criteria

- [x] AC-001. Use one typed step list and renderer for both purposes.
  Cover the exact offline plan digest, intended writes and expected
  outcomes, a single externally supplied authorization with a strict
  level-zero policy, restart, uncertainty and manual recovery in an
  explicit device proposal. Recheck the same purpose against all
  original inputs and a complete fresh Before. Deny a device proposal
  for loopback, unsupported routes and changed or matching input.
- [x] AC-002. Require explicit protected material for the device
  purpose. Preparation and the service reproduce the same proposal.
  A rehearsal pin cannot authorize the device purpose. Keep the
  existing loopback checks and prevent using a device journal there.
- [x] AC-003. Show the distinct purpose, consequence and full
  proposal on the one-use page. Require a matching response.
  Reject purpose substitution, ambiguous display and altered
  evidence before accepting a credential. Preserve historical
  rehearsal and property checks. No UI or receipt claims a result.

## Verification and evidence

Test both proposals with the registered archive, changed purpose and
input, and all step payloads. Test preparation, the Rust verifier
and the page with a synthetic authenticator and negative cases.
Run locked offline Clippy, formatting, private compiler regressions,
broker and connected loopback regressions, scope and whitespace checks.
Record source, command, fixture hashes, limitations and independent
review. Keep private material outside source control. Installed
cross-account and hardware tests remain with Task-027.

## Completion record

### Technical acceptance · 2026-12-29

Editor `54115a892e2386d4e36c3cea179af934fdc6113e`, macOS 27.2.1 arm64, Rust 1.99.1,
Python 3.14.6 and Node v25.6.1. Used the registered Glass Lite archive
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected proof used local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and the pinned
[historical property writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
The original compiler digest and rehearsal format are unchanged.

The physical proposal has a separate digest and WebAuthn subject.
Preparation, the selected service material, the challenge, private
assertion record, displayed steps, receipt and journal must all
agree on the purpose. Both loopback entries refuse physical selections.
The [contract](../docs/POC-C-DOWNLOAD-PLAN.md#physical-replacement-review)
documents the input and output versions.

Initial page checks failed in eight cases. A subsequent connection
test exposed a schema 1 restriction in the existing property reader.
The replacement client now has its own bounded reply path. The
property reader retains its original restriction. During another
run the wall clock advanced by over an hour between observations.
The stock peer and endpoint tests both stopped on expiry. No deadline
was relaxed. The complete rerun and final review-kind checks passed.

| Checks from editor root, except where noted | Result |
|---|---|
| [Compiler and independent peer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction), through `verify.sh` | 90 product tests including private inputs and four in-memory peer tests passed |
| `node --test experiments/task166-download-review/review_test.mjs` | 73 simulated page tests passed |
| `python3 -B experiments/task166-download-review/verify.py` | 56 verifier/store tests and one argument test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 77 verifier/peer tests and seven browser transport tests passed |
| [Standalone Task-153 commands](Task-166.md#technical-acceptance--2026-12-29) in `experiments/task153-broker` | Nine verifier tests and one compile-fail doctest passed |
| Locked offline Clippy with warnings denied, rustfmt, Node syntax, project scope and whitespace | PASS |

Private logs under `private/evidence/task166-download-approval-20261229/`.

| Log | SHA-256 |
|---|---|
| `t183-product-final.log` | `70822e1abbf823cbb2a3ca70e2e248d9785e2d26b79f62ed80616ef1ab155a1f` |
| `t183-device-page.log` | `37a180965544a2e8e39f5c014a8c2938f9e3403d32b361f00edd241d267bce8c` |
| `t183-purpose.log` | `eb24cdf1daf874884b661834bf86130df3946412ac65986e4f0ff08d27d6fa3a` |
| `t183-connected-purpose.log` | `c496177f1addee1b645abf361243b580a4ded851ddd8021b0ba257e3e10c105f` |
| `t183-property.log` | `89c53992e19024935abb66ee75d703dbca2d25d01a76f899ece14d206654658b` |

Independent static review found no material blocker. The tests used
a software authenticator, simulated DOM and owned local peers. The
device-purpose test stopped after the journal header. Real browser,
cross-account service, credential, network path and hardware tests
remain NOT RUN. No passkey or execution authority was issued for a
physical target.
