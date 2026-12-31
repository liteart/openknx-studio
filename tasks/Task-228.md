# Task-228: Combine protected validation with the connection diagnostic

| Field | Value |
|---|---|
| Task ID | Task-228 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / operator workflow |
| Requirement references | [R-022, R-023, R-030](../docs/REQUIREMENTS.md) |

Tasks 192, 196, 198 and 225 are Done. Follow the [diagnostic contract](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read).

- [x] Remove one duplicate privileged inspection from the private combined
  workflow. Retain separate fixed placement and diagnostic actions,
  standalone inspection mode and fresh authentication per invocation.
- [x] Preserve the ordinary operator checks and verify the new templates
  offline. No sudoers, permissions, installation or policy changes.

## Evidence · 2026-12-31

Static review of editor source `4ef753d9715b21031a8d2113efe2d53c2963617c`
confirmed that `connection_check.rs` routes the installed diagnostic to
`review_endpoint.rs`, which calls the same `replacement_host::qualify`.
Binding checks the handler and validates the ACL through
`macos_service/socket_access.rs`. ACL validation during binding may
occur later than in a standalone inspection. Both receipts remain
required. The Task-227 connected regression passed with this path.

The private Task-027 directory `diagnostic-template-228` retains
`build.py` (SHA-256 `4cb2582d2e36b5805cf5228057b8b29a9eddd03d0f52a5f5d8a2193487ab3de3`)
and `check.py` (`032585fa12e61105e2ef9fabc72bf167c40f1910655bb1e017ce6ed75cd5ada0`).
On macOS 27.2.1, `python3 -IB build.py --templates` produced three
non-executable templates once using source pins, zsh syntax checks and
Python compilation. `python3 -IB check.py --offline` confirmed two
fixed sudo calls instead of three, zero in the client, and rejected
seven mutations. Historical scripts and evidence remain unchanged.
Actual prompts, protected placement, Windows and hardware were NOT RUN.
