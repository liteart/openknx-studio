# Task Index

This backlog contains **240 individually specified tasks**, numbered Task-001 through Task-240. Every task has its own Markdown file. IDs above Task-240 are unallocated.

All implementation/report statuses initially are **Not started**. This kit specifies work; it does not assert that tests, forks, code or releases already exist. Task dependencies and explicit phase-gate outcomes both govern readiness. A NO-GO report does not unlock the next stage.

Read [GOALS.md](GOALS.md), [AGENTS.md](AGENTS.md), [ROADMAP.md](docs/ROADMAP.md) and [RISKS-AND-INPUTS.md](docs/RISKS-AND-INPUTS.md) first. Functional/non-functional requirements, test cases, external blockers and completion records are inside each task.

Under [ADR-022](docs/ADR-022-household-testing.md), every test may use the household installation. In all tasks a lab or bench means the selected test environment, including the home installation. An operation grant is still specific to the intended actions and targets.

## Starting order

Start with Task-001 through Task-004 and obtain the actual fixture/rights/environment inputs. Original-DCA work, fork protocol work and the narrow product parser can proceed in parallel only once their individual dependencies are satisfied. Do not start Task-029 or other Alpha work until Task-028 explicitly records GO.

## Stage summary

| Stage | Task IDs | Count | Gate |
|---|---|---:|---|
| PoCs and feasibility gate | Task-001 to Task-028 | 28 | Task-028 |
| Additional PoC investigations, protocol work and test reliability | Task-139 to Task-149, Task-151 to Task-240 | 101 | No gate unlocked. Task-005 still governs provisioning |
| Alpha integration | Task-029 to Task-092 | 64 | Task-092 |
| Beta functionality | Task-093 to Task-112 | 20 | Task-112 |
| Release candidate | Task-113 to Task-125 | 13 | Task-125 |
| Release packaging/publication | Task-126 to Task-129 | 4 | Task-128 / Task-129 |
| Post-v1 optional direction | Task-130 to Task-137 | 8 | Explicit future approval |

## PoCs and feasibility gate

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-001](tasks/Task-001.md) | Establish the executable scope and decision baseline | knx-editor / documentation | None |
| [Task-002](tasks/Task-002.md) | Create two isolated repositories and preserve licenses | knx-editor + knust-fork / repository setup | [Task-001](tasks/Task-001.md) |
| [Task-003](tasks/Task-003.md) | Pin minimum PoC toolchains and verification commands | knx-editor + knust-fork / build tooling | [Task-002](tasks/Task-002.md) |
| [Task-004](tasks/Task-004.md) | Register reference artifacts and the test environment | knx-editor / private test fixtures | [Task-001](tasks/Task-001.md), [Task-002](tasks/Task-002.md) |
| [Task-005](tasks/Task-005.md) | Qualify owner-authorized DCA and SDK dependencies | knx-editor / dca-host dependency review | [Task-004](tasks/Task-004.md) |
| [Task-006](tasks/Task-006.md) | Inspect the original MDT DCA package without executing it | knx-editor / poc/dca-inspect (Rust) | [Task-003](tasks/Task-003.md), [Task-004](tasks/Task-004.md) |
| [Task-007](tasks/Task-007.md) | Build a minimum Windows STA DCA host shell | knx-editor / poc/dca-host (C#/.NET) | [Task-003](tasks/Task-003.md), [Task-005](tasks/Task-005.md) |
| [Task-008](tasks/Task-008.md) | Map the actual ETS SDK surface used by the reference DCA | knx-editor / poc/dca-host analysis | [Task-005](tasks/Task-005.md), [Task-006](tasks/Task-006.md), [Task-007](tasks/Task-007.md) |
| [Task-009](tasks/Task-009.md) | Implement only the required offline SDK compatibility surface | knx-editor / poc/dca-host (C#/.NET) | [Task-008](tasks/Task-008.md) |
| [Task-010](tasks/Task-010.md) | Initialize and display the unchanged original MDT DCA | knx-editor / poc/dca-host (C#/.NET) | [Task-009](tasks/Task-009.md), [Task-011](tasks/Task-011.md) for visible UI; [ADR-011](docs/ADR-011-dca-context-before-ui.md), [Task-195](tasks/Task-195.md) for the updated guest |
| [Task-011](tasks/Task-011.md) | Supply one coherent device and product context to the DCA | knx-editor / poc/dca-host fixture context | [Task-009](tasks/Task-009.md), [Task-004](tasks/Task-004.md); [ADR-011](docs/ADR-011-dca-context-before-ui.md) |
| [Task-012](tasks/Task-012.md) | Round-trip one original DCA configuration change | knx-editor / poc/dca-host state bridge | [Task-011](tasks/Task-011.md) |
| [Task-013](tasks/Task-013.md) | Demonstrate fail-closed PoC DCA bus isolation | knx-editor / poc/dca-host test harness | [Task-012](tasks/Task-012.md), [Task-201](tasks/Task-201.md) for the original group-menu candidate |
| [Task-014](tasks/Task-014.md) | Record PoC A evidence and its exact limitations | knx-editor / poc reports | [Task-010](tasks/Task-010.md), [Task-012](tasks/Task-012.md), [Task-013](tasks/Task-013.md) |
| [Task-015](tasks/Task-015.md) | Audit the pinned knust fork against the PoC operations | knust-fork / protocol audit | [Task-002](tasks/Task-002.md), [Task-003](tasks/Task-003.md), [Task-004](tasks/Task-004.md) |
| [Task-016](tasks/Task-016.md) | Build a tiny deterministic KNX management peer simulator | knust-fork / tests and test support | [Task-015](tasks/Task-015.md) |
| [Task-017](tasks/Task-017.md) | Implement and verify minimum non-secure tunneling | knust-fork / KNXnet-IP transport | [Task-015](tasks/Task-015.md), [Task-016](tasks/Task-016.md) |
| [Task-018](tasks/Task-018.md) | Read and identify the reference device through KNX management | knust-fork / device management | [Task-017](tasks/Task-017.md) |
| [Task-019](tasks/Task-019.md) | Implement minimum generic KNX property reads | knust-fork / property services | [Task-016](tasks/Task-016.md), [Task-018](tasks/Task-018.md) |
| [Task-020](tasks/Task-020.md) | Implement an explicitly authorized reversible property write | knust-fork / property services | [Task-019](tasks/Task-019.md), [Task-004](tasks/Task-004.md); [Task-151](tasks/Task-151.md) and [Task-152](tasks/Task-152.md) for the selected test path |
| [Task-021](tasks/Task-021.md) | Add only the selected profile memory and load-state primitives | knust-fork / low-level management | [Task-015](tasks/Task-015.md), [Task-016](tasks/Task-016.md), [Task-018](tasks/Task-018.md), [Task-004](tasks/Task-004.md) |
| [Task-022](tasks/Task-022.md) | Record PoC B hardware read-write evidence | knust-fork / examples and PoC report | [Task-018](tasks/Task-018.md), [Task-019](tasks/Task-019.md), [Task-020](tasks/Task-020.md), [Task-021](tasks/Task-021.md) |
| [Task-023](tasks/Task-023.md) | Parse only the selected KNXPROD application for PoC C | knx-editor / poc/product-download (Rust) | [Task-003](tasks/Task-003.md), [Task-004](tasks/Task-004.md) |
| [Task-024](tasks/Task-024.md) | Encode a minimum parameter change into the reference image | knx-editor / poc/product-download compiler | [Task-023](tasks/Task-023.md) |
| [Task-025](tasks/Task-025.md) | Compile one group and object association for the reference device | knx-editor / poc/product-download compiler | [Task-023](tasks/Task-023.md), [Task-024](tasks/Task-024.md) |
| [Task-026](tasks/Task-026.md) | Assemble the minimum complete reference download plan | knx-editor / poc/product-download load plan | [Task-021](tasks/Task-021.md), [Task-024](tasks/Task-024.md), [Task-025](tasks/Task-025.md) |
| [Task-027](tasks/Task-027.md) | Execute and verify the minimum independent application download | knx-editor / poc/product-download hardware test | [Task-022](tasks/Task-022.md), [Task-026](tasks/Task-026.md), [Task-004](tasks/Task-004.md), [Task-165](tasks/Task-165.md), [Task-166](tasks/Task-166.md), [Task-167](tasks/Task-167.md), [Task-168](tasks/Task-168.md), [Task-169](tasks/Task-169.md), [Task-170](tasks/Task-170.md), [Task-171](tasks/Task-171.md), [Task-172](tasks/Task-172.md), [Task-173](tasks/Task-173.md), [Task-174](tasks/Task-174.md), [Task-175](tasks/Task-175.md), [Task-176](tasks/Task-176.md), [Task-177](tasks/Task-177.md), [Task-178](tasks/Task-178.md), [Task-179](tasks/Task-179.md), [Task-180](tasks/Task-180.md), [Task-181](tasks/Task-181.md), [Task-182](tasks/Task-182.md), [Task-183](tasks/Task-183.md), [Task-184](tasks/Task-184.md), [Task-185](tasks/Task-185.md), [Task-186](tasks/Task-186.md), [Task-187](tasks/Task-187.md), [Task-188](tasks/Task-188.md), [Task-189](tasks/Task-189.md), [Task-190](tasks/Task-190.md), [Task-191](tasks/Task-191.md), [Task-192](tasks/Task-192.md), [Task-193](tasks/Task-193.md), [Task-194](tasks/Task-194.md), [Task-196](tasks/Task-196.md), [Task-197](tasks/Task-197.md), [Task-198](tasks/Task-198.md), [Task-199](tasks/Task-199.md), [Task-200](tasks/Task-200.md) for hardware |
| [Task-028](tasks/Task-028.md) | Decide the PoC gate before any product infrastructure | knx-editor / governance | [Task-014](tasks/Task-014.md), [Task-022](tasks/Task-022.md), [Task-027](tasks/Task-027.md) |

## Alpha integration

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-029](tasks/Task-029.md) | Create the production Rust workspace with boundary checks | knx-editor / workspace | [Task-028](tasks/Task-028.md) |
| [Task-030](tasks/Task-030.md) | Define stable errors and diagnostic event envelopes | knx-editor / domain and diagnostics | [Task-029](tasks/Task-029.md) |
| [Task-031](tasks/Task-031.md) | Introduce English-first localization in the Rust core | knx-editor / localization | [Task-030](tasks/Task-030.md) |
| [Task-032](tasks/Task-032.md) | Define versioned project and entity JSON schemas | knx-editor / domain schemas | [Task-029](tasks/Task-029.md), [Task-030](tasks/Task-030.md) |
| [Task-033](tasks/Task-033.md) | Implement deterministic multi-file serialization | knx-editor / persistence serialization | [Task-032](tasks/Task-032.md) |
| [Task-034](tasks/Task-034.md) | Implement immutable artifacts and versioned opaque state blobs | knx-editor / artifact storage | [Task-032](tasks/Task-032.md), [Task-033](tasks/Task-033.md) |
| [Task-035](tasks/Task-035.md) | Load and validate a complete accepted project snapshot | knx-editor / project repository reader | [Task-032](tasks/Task-032.md), [Task-033](tasks/Task-033.md), [Task-034](tasks/Task-034.md) |
| [Task-036](tasks/Task-036.md) | Implement isolated changesets and optimistic revision checks | knx-editor / domain command service | [Task-030](tasks/Task-030.md), [Task-035](tasks/Task-035.md) |
| [Task-037](tasks/Task-037.md) | Commit multi-file changes with a recoverable Git transaction | knx-editor / persistence transaction writer | [Task-033](tasks/Task-033.md), [Task-035](tasks/Task-035.md), [Task-036](tasks/Task-036.md) |
| [Task-038](tasks/Task-038.md) | Recover interrupted configuration transactions deterministically | knx-editor / startup recovery | [Task-037](tasks/Task-037.md) |
| [Task-039](tasks/Task-039.md) | Expose automatic local configuration history and restore | knx-editor / local Git service | [Task-037](tasks/Task-037.md), [Task-038](tasks/Task-038.md) |
| [Task-040](tasks/Task-040.md) | Build a disposable revision-tagged SQLite read projection | knx-editor / cache | [Task-035](tasks/Task-035.md), [Task-038](tasks/Task-038.md), [Task-039](tasks/Task-039.md) |
| [Task-041](tasks/Task-041.md) | Detect and validate external filesystem and Git changes | knx-editor / project watcher and adoption | [Task-035](tasks/Task-035.md), [Task-036](tasks/Task-036.md), [Task-038](tasks/Task-038.md), [Task-040](tasks/Task-040.md) |
| [Task-042](tasks/Task-042.md) | Persist job journals and deployment receipts as files | knx-editor / operational state store | [Task-030](tasks/Task-030.md), [Task-033](tasks/Task-033.md), [Task-034](tasks/Task-034.md), [Task-038](tasks/Task-038.md) |
| [Task-043](tasks/Task-043.md) | Export and restore a complete offline project backup | knx-editor / backup service | [Task-034](tasks/Task-034.md), [Task-039](tasks/Task-039.md), [Task-040](tasks/Task-040.md), [Task-042](tasks/Task-042.md) |
| [Task-044](tasks/Task-044.md) | Harden KNXPROD archive and XML ingestion | knx-editor / product-engine import boundary | [Task-023](tasks/Task-023.md), [Task-029](tasks/Task-029.md), [Task-030](tasks/Task-030.md), [Task-034](tasks/Task-034.md) |
| [Task-045](tasks/Task-045.md) | Introduce versioned product schema adapters and normalized IR | knx-editor / product-engine schema layer | [Task-044](tasks/Task-044.md), [Task-032](tasks/Task-032.md) |
| [Task-046](tasks/Task-046.md) | Resolve product hardware and application catalog relationships | knx-editor / product catalog | [Task-045](tasks/Task-045.md) |
| [Task-047](tasks/Task-047.md) | Implement typed parameter definitions and value validation | knx-editor / configuration engine | [Task-045](tasks/Task-045.md), [Task-046](tasks/Task-046.md), [Task-030](tasks/Task-030.md) |
| [Task-048](tasks/Task-048.md) | Resolve parameter and object references with correct scope | knx-editor / configuration engine | [Task-047](tasks/Task-047.md) |
| [Task-049](tasks/Task-049.md) | Evaluate dynamic parameter conditions deterministically | knx-editor / configuration engine | [Task-048](tasks/Task-048.md) |
| [Task-050](tasks/Task-050.md) | Resolve effective communication objects and associations | knx-editor / configuration engine | [Task-048](tasks/Task-048.md), [Task-049](tasks/Task-049.md) |
| [Task-051](tasks/Task-051.md) | Support qualified module and repeated-channel instances | knx-editor / configuration engine | [Task-049](tasks/Task-049.md), [Task-050](tasks/Task-050.md) |
| [Task-052](tasks/Task-052.md) | Pin product versions and preview explicit application upgrades | knx-editor / catalog lifecycle | [Task-034](tasks/Task-034.md), [Task-046](tasks/Task-046.md), [Task-051](tasks/Task-051.md), [Task-036](tasks/Task-036.md) |
| [Task-053](tasks/Task-053.md) | Publish per-product compatibility diagnostics | knx-editor / catalog capability service | [Task-045](tasks/Task-045.md), [Task-047](tasks/Task-047.md), [Task-048](tasks/Task-048.md), [Task-049](tasks/Task-049.md), [Task-050](tasks/Task-050.md), [Task-051](tasks/Task-051.md), [Task-052](tasks/Task-052.md) |
| [Task-054](tasks/Task-054.md) | Implement device and topology lifecycle commands | knx-editor / domain devices and topology | [Task-036](tasks/Task-036.md), [Task-046](tasks/Task-046.md), [Task-050](tasks/Task-050.md), [Task-053](tasks/Task-053.md) |
| [Task-055](tasks/Task-055.md) | Implement shared semantic signals and endpoint memberships | knx-editor / domain graph | [Task-050](tasks/Task-050.md), [Task-054](tasks/Task-054.md), [Task-032](tasks/Task-032.md) |
| [Task-056](tasks/Task-056.md) | Allocate and preserve stable KNX group-address bindings | knx-editor / graph allocation | [Task-055](tasks/Task-055.md), [Task-054](tasks/Task-054.md) |
| [Task-057](tasks/Task-057.md) | Implement parameter and graph edit domain commands | knx-editor / application commands | [Task-036](tasks/Task-036.md), [Task-047](tasks/Task-047.md), [Task-049](tasks/Task-049.md), [Task-055](tasks/Task-055.md), [Task-056](tasks/Task-056.md) |
| [Task-058](tasks/Task-058.md) | Validate graph DPT and communication semantics | knx-editor / graph validation | [Task-050](tasks/Task-050.md), [Task-055](tasks/Task-055.md), [Task-056](tasks/Task-056.md), [Task-057](tasks/Task-057.md) |
| [Task-059](tasks/Task-059.md) | Calculate deterministic configuration impact | knx-editor / impact analysis | [Task-052](tasks/Task-052.md), [Task-054](tasks/Task-054.md), [Task-057](tasks/Task-057.md), [Task-058](tasks/Task-058.md) |
| [Task-060](tasks/Task-060.md) | Stabilize the fork public management API for the editor | knust-fork / public API | [Task-015](tasks/Task-015.md), [Task-021](tasks/Task-021.md), [Task-028](tasks/Task-028.md) |
| [Task-061](tasks/Task-061.md) | Bound segmented property and memory transfers | knust-fork / management transfers | [Task-060](tasks/Task-060.md), [Task-016](tasks/Task-016.md) |
| [Task-062](tasks/Task-062.md) | Enforce protocol session lifecycle and bounded failure behavior | knust-fork / protocol sessions | [Task-060](tasks/Task-060.md), [Task-061](tasks/Task-061.md), [Task-017](tasks/Task-017.md) |
| [Task-063](tasks/Task-063.md) | Qualify individual-address programming on the selected installation | knust-fork / individual address services | [Task-060](tasks/Task-060.md), [Task-062](tasks/Task-062.md), [Task-004](tasks/Task-004.md) |
| [Task-064](tasks/Task-064.md) | Expose bounded group monitoring and verified DPT helpers | knust-fork / monitoring and DPT API | [Task-060](tasks/Task-060.md), [Task-062](tasks/Task-062.md) |
| [Task-065](tasks/Task-065.md) | Regression-test the non-secure protocol feature set | knust-fork / protocol qualification | [Task-061](tasks/Task-061.md), [Task-062](tasks/Task-062.md), [Task-063](tasks/Task-063.md), [Task-064](tasks/Task-064.md) |
| [Task-066](tasks/Task-066.md) | Implement production device-image compilation | knx-editor / compiler | [Task-047](tasks/Task-047.md), [Task-048](tasks/Task-048.md), [Task-050](tasks/Task-050.md), [Task-051](tasks/Task-051.md), [Task-060](tasks/Task-060.md), [Task-024](tasks/Task-024.md), [Task-025](tasks/Task-025.md) |
| [Task-067](tasks/Task-067.md) | Interpret only qualified product load procedures | knx-editor / compiler load profiles | [Task-026](tasks/Task-026.md), [Task-053](tasks/Task-053.md), [Task-066](tasks/Task-066.md), [Task-060](tasks/Task-060.md) |
| [Task-068](tasks/Task-068.md) | Create reproducible immutable plans and compiler fingerprints | knx-editor / compiler plan model | [Task-059](tasks/Task-059.md), [Task-066](tasks/Task-066.md), [Task-067](tasks/Task-067.md), [Task-034](tasks/Task-034.md) |
| [Task-069](tasks/Task-069.md) | Implement target identity and capacity preflight | knx-editor / deployment preflight | [Task-053](tasks/Task-053.md), [Task-060](tasks/Task-060.md), [Task-068](tasks/Task-068.md), [Task-058](tasks/Task-058.md) |
| [Task-070](tasks/Task-070.md) | Enforce human-only exact-plan and DCA operation grants | knx-editor / authorization and operator CLI | [Task-030](tasks/Task-030.md), [Task-068](tasks/Task-068.md), [Task-069](tasks/Task-069.md) |
| [Task-071](tasks/Task-071.md) | Execute durable sequential programming jobs | knx-editor / deployment executor | [Task-042](tasks/Task-042.md), [Task-065](tasks/Task-065.md), [Task-067](tasks/Task-067.md), [Task-069](tasks/Task-069.md), [Task-070](tasks/Task-070.md) |
| [Task-072](tasks/Task-072.md) | Recover interrupted deployment jobs without false rollback | knx-editor / deployment recovery | [Task-042](tasks/Task-042.md), [Task-071](tasks/Task-071.md) |
| [Task-073](tasks/Task-073.md) | Compare desired, compiled, deployed and observed states | knx-editor / deployment status | [Task-059](tasks/Task-059.md), [Task-068](tasks/Task-068.md), [Task-071](tasks/Task-071.md), [Task-072](tasks/Task-072.md), [Task-040](tasks/Task-040.md) |
| [Task-074](tasks/Task-074.md) | Register and verify unchanged DCA packages | knx-editor / DCA registry | [Task-006](tasks/Task-006.md), [Task-034](tasks/Task-034.md), [Task-053](tasks/Task-053.md), [Task-029](tasks/Task-029.md) |
| [Task-075](tasks/Task-075.md) | Supervise the Windows DCA worker with versioned local IPC | knx-editor / Rust DCA manager + dca-host | [Task-007](tasks/Task-007.md), [Task-010](tasks/Task-010.md), [Task-029](tasks/Task-029.md), [Task-030](tasks/Task-030.md), [Task-074](tasks/Task-074.md) |
| [Task-076](tasks/Task-076.md) | Map required ETS project/device contracts to Rust services | knx-editor / DCA bridge and SDK adapter | [Task-009](tasks/Task-009.md), [Task-011](tasks/Task-011.md), [Task-054](tasks/Task-054.md), [Task-057](tasks/Task-057.md), [Task-075](tasks/Task-075.md) |
| [Task-077](tasks/Task-077.md) | Persist real DCA state through editor changesets | knx-editor / DCA state integration | [Task-012](tasks/Task-012.md), [Task-034](tasks/Task-034.md), [Task-036](tasks/Task-036.md), [Task-037](tasks/Task-037.md), [Task-076](tasks/Task-076.md) |
| [Task-078](tasks/Task-078.md) | Mediate original DCA bus requests through Rust and knust | knx-editor / DCA bridge + knust public API | [Task-013](tasks/Task-013.md), [Task-060](tasks/Task-060.md), [Task-069](tasks/Task-069.md), [Task-070](tasks/Task-070.md), [Task-071](tasks/Task-071.md), [Task-076](tasks/Task-076.md) |
| [Task-079](tasks/Task-079.md) | Authorize interactive DCA operations and session effects | knx-editor / DCA authorization | [Task-070](tasks/Task-070.md), [Task-075](tasks/Task-075.md), [Task-078](tasks/Task-078.md) |
| [Task-080](tasks/Task-080.md) | Describe DCA capabilities and interaction requirements | knx-editor / DCA capability service | [Task-053](tasks/Task-053.md), [Task-075](tasks/Task-075.md), [Task-077](tasks/Task-077.md), [Task-078](tasks/Task-078.md), [Task-079](tasks/Task-079.md) |
| [Task-081](tasks/Task-081.md) | Constrain DCA worker failures and access | knx-editor / Windows worker containment | [Task-075](tasks/Task-075.md), [Task-078](tasks/Task-078.md), [Task-079](tasks/Task-079.md) |
| [Task-082](tasks/Task-082.md) | Qualify original DCA lifecycle, state and mediated read integration | knx-editor / DCA integration tests | [Task-076](tasks/Task-076.md), [Task-077](tasks/Task-077.md), [Task-078](tasks/Task-078.md), [Task-079](tasks/Task-079.md), [Task-080](tasks/Task-080.md), [Task-081](tasks/Task-081.md) |
| [Task-083](tasks/Task-083.md) | Implement a bounded MCP stdio server using the Rust SDK | knx-editor / mcp-server | [Task-029](tasks/Task-029.md), [Task-030](tasks/Task-030.md), [Task-031](tasks/Task-031.md) |
| [Task-084](tasks/Task-084.md) | Provide revision-aware paginated project and catalog resources | knx-editor / MCP resources | [Task-035](tasks/Task-035.md), [Task-040](tasks/Task-040.md), [Task-053](tasks/Task-053.md), [Task-055](tasks/Task-055.md), [Task-080](tasks/Task-080.md), [Task-083](tasks/Task-083.md) |
| [Task-085](tasks/Task-085.md) | Expose project, catalog and changeset MCP tools | knx-editor / MCP project tools | [Task-036](tasks/Task-036.md), [Task-037](tasks/Task-037.md), [Task-039](tasks/Task-039.md), [Task-043](tasks/Task-043.md), [Task-044](tasks/Task-044.md), [Task-083](tasks/Task-083.md), [Task-084](tasks/Task-084.md) |
| [Task-086](tasks/Task-086.md) | Expose device and semantic-connection MCP tools | knx-editor / MCP configuration tools | [Task-054](tasks/Task-054.md), [Task-055](tasks/Task-055.md), [Task-056](tasks/Task-056.md), [Task-057](tasks/Task-057.md), [Task-058](tasks/Task-058.md), [Task-059](tasks/Task-059.md), [Task-085](tasks/Task-085.md) |
| [Task-087](tasks/Task-087.md) | Expose compile, preflight and approved deployment MCP tools | knx-editor / MCP deployment tools | [Task-068](tasks/Task-068.md), [Task-069](tasks/Task-069.md), [Task-070](tasks/Task-070.md), [Task-071](tasks/Task-071.md), [Task-072](tasks/Task-072.md), [Task-073](tasks/Task-073.md), [Task-083](tasks/Task-083.md) |
| [Task-088](tasks/Task-088.md) | Expose original DCA session tools with honest interaction status | knx-editor / MCP DCA tools | [Task-080](tasks/Task-080.md), [Task-082](tasks/Task-082.md), [Task-083](tasks/Task-083.md), [Task-087](tasks/Task-087.md) |
| [Task-089](tasks/Task-089.md) | Expose durable job status and bounded bus diagnostics | knx-editor / MCP jobs and diagnostics | [Task-042](tasks/Task-042.md), [Task-064](tasks/Task-064.md), [Task-071](tasks/Task-071.md), [Task-072](tasks/Task-072.md), [Task-073](tasks/Task-073.md), [Task-083](tasks/Task-083.md), [Task-087](tasks/Task-087.md) |
| [Task-090](tasks/Task-090.md) | Test MCP misuse, idempotency and authority boundaries | knx-editor / MCP security and contract tests | [Task-084](tasks/Task-084.md), [Task-085](tasks/Task-085.md), [Task-086](tasks/Task-086.md), [Task-087](tasks/Task-087.md), [Task-088](tasks/Task-088.md), [Task-089](tasks/Task-089.md) |
| [Task-091](tasks/Task-091.md) | Run the first complete headless MCP engineering workflow | knx-editor / end-to-end tests | [Task-043](tasks/Task-043.md), [Task-065](tasks/Task-065.md), [Task-073](tasks/Task-073.md), [Task-082](tasks/Task-082.md), [Task-085](tasks/Task-085.md), [Task-086](tasks/Task-086.md), [Task-087](tasks/Task-087.md), [Task-088](tasks/Task-088.md), [Task-089](tasks/Task-089.md), [Task-090](tasks/Task-090.md) |
| [Task-092](tasks/Task-092.md) | Approve the alpha integration gate | knx-editor / release governance | [Task-091](tasks/Task-091.md) |

## Beta functionality

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-093](tasks/Task-093.md) | Configure optional Git remotes and protected credentials | knx-editor / Git remote service | [Task-092](tasks/Task-092.md), [Task-039](tasks/Task-039.md), [Task-070](tasks/Task-070.md) |
| [Task-094](tasks/Task-094.md) | Push only an explicitly selected validated Git revision | knx-editor / Git push | [Task-093](tasks/Task-093.md), [Task-039](tasks/Task-039.md), [Task-043](tasks/Task-043.md) |
| [Task-095](tasks/Task-095.md) | Fetch and adopt validated fast-forward changes | knx-editor / Git fetch and pull | [Task-093](tasks/Task-093.md), [Task-035](tasks/Task-035.md), [Task-037](tasks/Task-037.md), [Task-041](tasks/Task-041.md) |
| [Task-096](tasks/Task-096.md) | Support explicit branch switching and non-destructive restore | knx-editor / Git branches | [Task-039](tasks/Task-039.md), [Task-041](tasks/Task-041.md), [Task-095](tasks/Task-095.md) |
| [Task-097](tasks/Task-097.md) | Merge project JSON semantically by stable identity | knx-editor / Git semantic merge | [Task-032](tasks/Task-032.md), [Task-035](tasks/Task-035.md), [Task-055](tasks/Task-055.md), [Task-056](tasks/Task-056.md), [Task-095](tasks/Task-095.md), [Task-096](tasks/Task-096.md) |
| [Task-098](tasks/Task-098.md) | Verify artifact portability across clones and remotes | knx-editor / Git artifact transport policy | [Task-034](tasks/Task-034.md), [Task-043](tasks/Task-043.md), [Task-094](tasks/Task-094.md), [Task-095](tasks/Task-095.md), [Task-097](tasks/Task-097.md) |
| [Task-099](tasks/Task-099.md) | Register KNXPROJ fixtures and safe import preparation | knx-editor / project-import boundary | [Task-092](tasks/Task-092.md), [Task-044](tasks/Task-044.md), [Task-004](tasks/Task-004.md) |
| [Task-100](tasks/Task-100.md) | Import project identity, topology and device instances | knx-editor / KNXPROJ structural import | [Task-099](tasks/Task-099.md), [Task-046](tasks/Task-046.md), [Task-054](tasks/Task-054.md) |
| [Task-101](tasks/Task-101.md) | Import parameter assignments and group-object bindings | knx-editor / KNXPROJ configuration import | [Task-100](tasks/Task-100.md), [Task-047](tasks/Task-047.md), [Task-048](tasks/Task-048.md), [Task-050](tasks/Task-050.md), [Task-055](tasks/Task-055.md), [Task-056](tasks/Task-056.md), [Task-058](tasks/Task-058.md) |
| [Task-102](tasks/Task-102.md) | Preserve imported product artifacts and DCA state | knx-editor / KNXPROJ artifact and extension import | [Task-100](tasks/Task-100.md), [Task-101](tasks/Task-101.md), [Task-034](tasks/Task-034.md), [Task-074](tasks/Task-074.md), [Task-077](tasks/Task-077.md) |
| [Task-103](tasks/Task-103.md) | Preview and accept one-time KNXPROJ migration atomically | knx-editor / import orchestration and MCP | [Task-100](tasks/Task-100.md), [Task-101](tasks/Task-101.md), [Task-102](tasks/Task-102.md), [Task-035](tasks/Task-035.md), [Task-037](tasks/Task-037.md), [Task-043](tasks/Task-043.md), [Task-085](tasks/Task-085.md) |
| [Task-104](tasks/Task-104.md) | Qualify original MDT DALI discovery and identification | knx-editor / original DCA DALI qualification | [Task-092](tasks/Task-092.md), [Task-082](tasks/Task-082.md), [Task-079](tasks/Task-079.md), [Task-088](tasks/Task-088.md), [Task-004](tasks/Task-004.md) |
| [Task-105](tasks/Task-105.md) | Qualify original MDT DALI address and group assignments | knx-editor / original DCA DALI qualification | [Task-104](tasks/Task-104.md), [Task-077](tasks/Task-077.md), [Task-079](tasks/Task-079.md) |
| [Task-106](tasks/Task-106.md) | Qualify original MDT DALI scene editing and transfer | knx-editor / original DCA DALI qualification | [Task-105](tasks/Task-105.md), [Task-077](tasks/Task-077.md), [Task-079](tasks/Task-079.md) |
| [Task-107](tasks/Task-107.md) | Qualify original MDT HCL and schedule configuration | knx-editor / original DCA DALI qualification | [Task-105](tasks/Task-105.md), [Task-106](tasks/Task-106.md), [Task-077](tasks/Task-077.md), [Task-079](tasks/Task-079.md) |
| [Task-108](tasks/Task-108.md) | Qualify original MDT readback, diagnostics and gear replacement | knx-editor / original DCA DALI qualification | [Task-104](tasks/Task-104.md), [Task-105](tasks/Task-105.md), [Task-106](tasks/Task-106.md), [Task-107](tasks/Task-107.md), [Task-079](tasks/Task-079.md) |
| [Task-109](tasks/Task-109.md) | Inspect a separate original firmware-update DCA and workflow | knx-editor / firmware DCA qualification input | [Task-092](tasks/Task-092.md), [Task-004](tasks/Task-004.md), [Task-005](tasks/Task-005.md), [Task-074](tasks/Task-074.md), [Task-080](tasks/Task-080.md) |
| [Task-110](tasks/Task-110.md) | Run an approved original-DCA firmware update and verify recovery policy | knx-editor / original firmware DCA integration | [Task-109](tasks/Task-109.md), [Task-078](tasks/Task-078.md), [Task-079](tasks/Task-079.md), [Task-081](tasks/Task-081.md), [Task-088](tasks/Task-088.md), [Task-072](tasks/Task-072.md) |
| [Task-111](tasks/Task-111.md) | Publish per-function DCA qualification and unresolved gaps | knx-editor / compatibility matrix | [Task-103](tasks/Task-103.md), [Task-104](tasks/Task-104.md), [Task-105](tasks/Task-105.md), [Task-106](tasks/Task-106.md), [Task-107](tasks/Task-107.md), [Task-108](tasks/Task-108.md), [Task-110](tasks/Task-110.md), [Task-080](tasks/Task-080.md) |
| [Task-112](tasks/Task-112.md) | Approve the beta functionality and portability gate | knx-editor / release governance | [Task-098](tasks/Task-098.md), [Task-103](tasks/Task-103.md), [Task-111](tasks/Task-111.md), [Task-092](tasks/Task-092.md) |

## Release candidate

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-113](tasks/Task-113.md) | Build and smoke-test the declared platform packages | knx-editor + knust-fork / CI and packaging | [Task-112](tasks/Task-112.md), [Task-003](tasks/Task-003.md), [Task-029](tasks/Task-029.md) |
| [Task-114](tasks/Task-114.md) | Verify clean-machine ETS and service independence | knx-editor / installation qualification | [Task-113](tasks/Task-113.md), [Task-082](tasks/Task-082.md), [Task-103](tasks/Task-103.md), [Task-110](tasks/Task-110.md) |
| [Task-115](tasks/Task-115.md) | Fuzz and bound untrusted archive and configuration inputs | knx-editor + knust-fork / defensive tests | [Task-112](tasks/Task-112.md), [Task-044](tasks/Task-044.md), [Task-045](tasks/Task-045.md), [Task-065](tasks/Task-065.md), [Task-090](tasks/Task-090.md), [Task-099](tasks/Task-099.md) |
| [Task-116](tasks/Task-116.md) | Execute the full file, Git and cache crash matrix | knx-editor / persistence reliability | [Task-112](tasks/Task-112.md), [Task-037](tasks/Task-037.md), [Task-038](tasks/Task-038.md), [Task-040](tasks/Task-040.md), [Task-041](tasks/Task-041.md), [Task-042](tasks/Task-042.md), [Task-097](tasks/Task-097.md), [Task-098](tasks/Task-098.md) |
| [Task-117](tasks/Task-117.md) | Review threat model and enforce dangerous-operation boundaries | knx-editor / security review | [Task-112](tasks/Task-112.md), [Task-070](tasks/Task-070.md), [Task-079](tasks/Task-079.md), [Task-081](tasks/Task-081.md), [Task-090](tasks/Task-090.md), [Task-093](tasks/Task-093.md) |
| [Task-118](tasks/Task-118.md) | Audit release features, licenses and repository ownership | knx-editor + knust-fork / architecture audit | [Task-112](tasks/Task-112.md), [Task-065](tasks/Task-065.md), [Task-076](tasks/Task-076.md), [Task-078](tasks/Task-078.md), [Task-113](tasks/Task-113.md) |
| [Task-119](tasks/Task-119.md) | Audit English resources and localization invariants | knx-editor / localization qualification | [Task-031](tasks/Task-031.md), [Task-083](tasks/Task-083.md), [Task-088](tasks/Task-088.md), [Task-111](tasks/Task-111.md), [Task-113](tasks/Task-113.md) |
| [Task-120](tasks/Task-120.md) | Benchmark the declared performance and resource budgets | knx-editor / performance tests | [Task-112](tasks/Task-112.md), [Task-040](tasks/Task-040.md), [Task-059](tasks/Task-059.md), [Task-084](tasks/Task-084.md), [Task-116](tasks/Task-116.md) |
| [Task-121](tasks/Task-121.md) | Run the final hardware and application compatibility corpus | knx-editor + knust-fork / integration qualification | [Task-112](tasks/Task-112.md), [Task-113](tasks/Task-113.md), [Task-114](tasks/Task-114.md), [Task-116](tasks/Task-116.md) |
| [Task-122](tasks/Task-122.md) | Produce the dependency inventory and redistribution manifest | knx-editor + knust-fork / supply chain | [Task-113](tasks/Task-113.md), [Task-118](tasks/Task-118.md), [Task-005](tasks/Task-005.md) |
| [Task-123](tasks/Task-123.md) | Write operator, recovery and contributor documentation | knx-editor / documentation | [Task-111](tasks/Task-111.md), [Task-113](tasks/Task-113.md), [Task-114](tasks/Task-114.md), [Task-117](tasks/Task-117.md), [Task-119](tasks/Task-119.md), [Task-122](tasks/Task-122.md) |
| [Task-124](tasks/Task-124.md) | Freeze schema, API and migration compatibility contracts | knx-editor / compatibility contracts | [Task-112](tasks/Task-112.md), [Task-032](tasks/Task-032.md), [Task-068](tasks/Task-068.md), [Task-075](tasks/Task-075.md), [Task-083](tasks/Task-083.md), [Task-103](tasks/Task-103.md), [Task-119](tasks/Task-119.md) |
| [Task-125](tasks/Task-125.md) | Approve the release-candidate stabilization gate | knx-editor / release governance | [Task-113](tasks/Task-113.md), [Task-114](tasks/Task-114.md), [Task-115](tasks/Task-115.md), [Task-116](tasks/Task-116.md), [Task-117](tasks/Task-117.md), [Task-118](tasks/Task-118.md), [Task-119](tasks/Task-119.md), [Task-120](tasks/Task-120.md), [Task-121](tasks/Task-121.md), [Task-122](tasks/Task-122.md), [Task-123](tasks/Task-123.md), [Task-124](tasks/Task-124.md) |

## Release packaging/publication

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-126](tasks/Task-126.md) | Create immutable release artifacts and provenance | knx-editor + knust-fork / release build | [Task-125](tasks/Task-125.md) |
| [Task-127](tasks/Task-127.md) | Perform an independent cache-free restore and operation drill | knx-editor / release acceptance | [Task-126](tasks/Task-126.md), [Task-043](tasks/Task-043.md), [Task-098](tasks/Task-098.md), [Task-114](tasks/Task-114.md) |
| [Task-128](tasks/Task-128.md) | Obtain final release sign-off for scope and evidence | knx-editor / release governance | [Task-126](tasks/Task-126.md), [Task-127](tasks/Task-127.md), [Task-125](tasks/Task-125.md) |
| [Task-129](tasks/Task-129.md) | Publish the approved stable release and archive evidence | knx-editor + knust-fork / authorized release publication | [Task-128](tasks/Task-128.md) |

## Post-v1 optional direction

| Task | Subject | Component / Git project | Dependencies |
|---|---|---|---|
| [Task-130](tasks/Task-130.md) | Define the later visual client over the existing domain API | knx-editor / future visual-client design | [Task-129](tasks/Task-129.md), [Task-055](tasks/Task-055.md), [Task-058](tasks/Task-058.md), [Task-086](tasks/Task-086.md) |
| [Task-131](tasks/Task-131.md) | Implement a read-only device and signal graph view | knx-editor / visual client | [Task-130](tasks/Task-130.md), [Task-084](tasks/Task-084.md) |
| [Task-132](tasks/Task-132.md) | Implement previewed visual connection editing | knx-editor / visual client | [Task-131](tasks/Task-131.md), [Task-057](tasks/Task-057.md), [Task-058](tasks/Task-058.md), [Task-086](tasks/Task-086.md) |
| [Task-133](tasks/Task-133.md) | Persist visual layouts without affecting device compilation | knx-editor / visual layout persistence | [Task-131](tasks/Task-131.md), [Task-132](tasks/Task-132.md), [Task-033](tasks/Task-033.md), [Task-068](tasks/Task-068.md) |
| [Task-134](tasks/Task-134.md) | Specify an open native extension capability contract | knx-editor / extension API design | [Task-129](tasks/Task-129.md), [Task-080](tasks/Task-080.md) |
| [Task-135](tasks/Task-135.md) | Implement one synthetic Rust extension conformance example | knx-editor / native extension example | [Task-134](tasks/Task-134.md), [Task-070](tasks/Task-070.md), [Task-077](tasks/Task-077.md) |
| [Task-136](tasks/Task-136.md) | Evaluate an explicitly secured remote Windows DCA worker | knx-editor / remote DCA bridge | [Task-129](tasks/Task-129.md), [Task-075](tasks/Task-075.md), [Task-079](tasks/Task-079.md), [Task-081](tasks/Task-081.md), [Task-088](tasks/Task-088.md) |
| [Task-137](tasks/Task-137.md) | Evaluate a native fallback only after an explicit original-DCA blocker | knx-editor / optional native compatibility research | [Task-129](tasks/Task-129.md), [Task-134](tasks/Task-134.md), [Task-135](tasks/Task-135.md), [Task-111](tasks/Task-111.md) |

## Development tooling

| Task | Subject | Component | Dependencies |
|---|---|---|---|
| [Task-138](tasks/Task-138.md) | Configure project agents and model routing | Editor development tooling | Explicit user request; no product gate unlocked |

## Additional PoC dependency investigations

| Task | Subject | Component | Dependencies |
|---|---|---|---|
| [Task-139](tasks/Task-139.md) | Inventory and privately copy selected local ETS reference candidates | Editor developer tooling | Tasks 001, 002, 004; explicit local-copy authorization; no runtime gate unlocked |
| [Task-140](tasks/Task-140.md) | Map static DCA references against privately supplied SDK candidates | DCA compatibility research tooling | Tasks 001, 002, 004, 139; static-only, no runtime gate unlocked |
| [Task-141](tasks/Task-141.md) | Propagate inherited sequence property-test failures | knust-fork / offline test reliability | [Task-015](tasks/Task-015.md); no phase gate unlocked |
| [Task-142](tasks/Task-142.md) | Compare static DCA member signatures with private SDK candidates | Original-DCA metadata research | [Task-139](tasks/Task-139.md), [Task-140](tasks/Task-140.md); no runtime gate unlocked |
| [Task-143](tasks/Task-143.md) | Probe explicit Windows DCA assembly binding policy | Original-DCA binding research | [Task-142](tasks/Task-142.md); owner-authorized offline experiment, no runtime gate unlocked |
| [Task-144](tasks/Task-144.md) | Inspect original DCA entrypoints and exercise an owned STA shell | Bounded DCA compatibility research | [Task-143](tasks/Task-143.md); metadata and owned UI only, no runtime gate unlocked |
| [Task-145](tasks/Task-145.md) | Inspect the explicit Glass V3.1 static profile | Editor offline product inspection | Accepted bounded Task-023 parser and reviewed reference investigation; no gate unlocked |
| [Task-146](tasks/Task-146.md) | Reject frame lengths shorter than the fixed header | knust-fork / malformed-input parser bounds | Accepted Tasks 015 and 141; no phase gate unlocked |
| [Task-147](tasks/Task-147.md) | Check frame constructor lengths before narrowing | knust-fork / checked frame construction | Accepted Tasks 015, 141 and 146; no phase gate unlocked |
| [Task-148](tasks/Task-148.md) | Probe the original DCA constructor on a clean Windows host | Bounded original-DCA runtime research | Accepted Tasks 143 and 144; owned tests/review first; explicit constructor-only owner exception despite isolation FAIL; no gate unlocked |
| [Task-149](tasks/Task-149.md) | Preserve the mandatory cEMI TPCI control octet | knust-fork / cEMI codec | Accepted Tasks 015 and 147; no phase gate unlocked |
| [Task-151](tasks/Task-151.md) | Implement bounded connected KNX management sessions | knust-fork / KNX transport | Accepted Tasks 016, 017 and 019; no phase gate unlocked |
| [Task-152](tasks/Task-152.md) | Prototype plan-bound phone passkey approval | Editor / human approval PoC | Accepted Tasks 019 and 151; no phase gate unlocked |
| [Task-153](tasks/Task-153.md) | Prototype a protected local operator broker for KNX writes | Editor / operator authorization and guarded executor | Task-152 WebAuthn verifier and successful synthetic macOS ceremony; no phase gate unlocked |
| [Task-154](tasks/Task-154.md) | Inspect the Glass Lite project/11 application candidate | Editor / product-download inspection | Task-003, Task-004, Task-023; physical match remains unverified |
| [Task-155](tasks/Task-155.md) | Qualify a connected application-version read | Fork / read-only management example | Task-018, Task-019, Task-151; no phase gate unlocked |
| [Task-156](tasks/Task-156.md) | Qualify a Windows operation-journal boundary | Editor / guarded operation persistence | Task-003, Task-151; Task020 guard model as test contract |
| [Task-157](tasks/Task-157.md) | Correct extended cEMI frame layout | knust-fork / cEMI codec | Task-016 |
| [Task-158](tasks/Task-158.md) | Qualify the selected Glass Lite download profile | knx-editor / product-download compiler | Task-154 |
| [Task-159](tasks/Task-159.md) | Integrate reviewed KNX management and cEMI work | knust-fork | Task-016, Task-019, Task-151 |
| [Task-160](tasks/Task-160.md) | Accept bounded short extended management frames | knust-fork / connected management session | Task-151 |
| [Task-161](tasks/Task-161.md) | Read the KNXnet/IP tunnel APDU capacity | knust-fork / KNXnet/IP tunnel | Task-017, Task-151 |
| [Task-162](tasks/Task-162.md) | Determine the qualified path APDU bound | knust-fork / management transport | Task-151 |
| [Task-163](tasks/Task-163.md) | Encode bounded classic long memory blocks | knust-fork / classic memory services | Task-016, Task-019, Task-151 |
| [Task-164](tasks/Task-164.md) | Prepare a bounded read-only memory snapshot | knust-fork / read-only management example | Task-018, Task-019, Task-151 |
| [Task-165](tasks/Task-165.md) | Dispatch qualified connected classic memory writes | knust-fork / connected management | Task-021, Task-160, Task-162, Task-163 |
| [Task-166](tasks/Task-166.md) | Bind a passkey ceremony to a reviewed application replacement | knx-editor / operator verification | Task-152, Task-153, Task-026, Task-165 |
| [Task-167](tasks/Task-167.md) | Preserve the spent property record through one replacement review | knx-editor / temporary operator broker | Task-022, Task-153, Task-166 |
| [Task-168](tasks/Task-168.md) | Present the exact replacement review before the passkey prompt | knx-editor / temporary operator broker | Task-153, Task-166, Task-167 |
| [Task-169](tasks/Task-169.md) | Serve one replacement review through the operator browser | knx-editor / temporary operator broker | Task-153, Task-167, Task-168 |
| [Task-170](tasks/Task-170.md) | Rebuild the selected plan from protected replacement inputs | knx-editor / temporary operator broker | Task-026, Task-166, Task-167, Task-168 |
| [Task-171](tasks/Task-171.md) | Collect the five readback spans in short confirmed sessions | knx-editor / temporary operator broker | Task-022, Task-026, Task-165, Task-167, Task-170 |
| [Task-172](tasks/Task-172.md) | Qualify a one-shot replacement host and exercise its local handler | knx-editor / temporary operator broker | Task-022, Task-153, Task-169, Task-170, Task-171 |
| [Task-173](tasks/Task-173.md) | Observe selected switch writes through a bounded UDP tunnel | knust-fork / passive group observation | Task-015, Task-016, Task-017, Task-165 |
| [Task-174](tasks/Task-174.md) | Correlate two switch commands with independent feedback | knx-editor / poc/product-download functional test | Task-022, Task-026, Task-173 |
| [Task-175](tasks/Task-175.md) | Refuse a late first unload and preserve time for independent verification | knx-editor / temporary download dispatcher | Task-026, Task-165, Task-166, Task-171, Task-172 |
| [Task-176](tasks/Task-176.md) | Prepare a non-authorizing replacement selection from independent evidence | knx-editor / temporary operator broker | Task-022, Task-026, Task-170, Task-172 |
| [Task-177](tasks/Task-177.md) | Build and verify a private check-only replacement candidate | knx-editor / temporary operator broker | Task-172, Task-176 |
| [Task-178](tasks/Task-178.md) | Separate the replacement review endpoint and rehearse one admission | knx-editor / temporary operator broker | Task-169, Task-170, Task-172, Task-175, Task-176, Task-177 |
| [Task-179](tasks/Task-179.md) | Record a bounded passive observation of the selected switch and feedback | knx-editor / poc/product-download functional test | Task-022, Task-026, Task-173, Task-174 |
| [Task-180](tasks/Task-180.md) | Independently acquire and compare the selected post-download image | knx-editor / poc/product-download readback | Task-022, Task-026, Task-165, Task-171, Task-179 |
| [Task-181](tasks/Task-181.md) | Admit one replacement operator under the installed host lease | knx-editor / temporary operator broker | Task-153, Task-170, Task-172, Task-178 |
| [Task-182](tasks/Task-182.md) | Measure the selected continuous preflight without authorization or writes | knx-editor / poc/product-download readback | Task-022, Task-026, Task-165, Task-171, Task-180 |
| [Task-183](tasks/Task-183.md) | Bind the operator review to a physical replacement | knx-editor / poc/product-download and temporary operator broker | Task-026, Task-165, Task-166, Task-168, Task-169, Task-170, Task-176, Task-181 |
| [Task-184](tasks/Task-184.md) | Collect a single device authorization input on the host terminal | knx-editor / temporary operator broker | Task-165, Task-166, Task-181, Task-183 |
| [Task-185](tasks/Task-185.md) | Bind the continuous starting observation to the protected device selection | knx-editor / temporary operator broker | Task-026, Task-165, Task-170, Task-171, Task-172, Task-181, Task-182, Task-183 |
| [Task-186](tasks/Task-186.md) | Carry the protected route binding into the device execution journal | knx-editor / temporary operator broker | Task-166, Task-167, Task-170, Task-172, Task-183, Task-185 |
| [Task-187](tasks/Task-187.md) | Consume the protected device review through one verified operator connection | knx-editor / temporary operator broker | Task-166, Task-168, Task-169, Task-170, Task-172, Task-178, Task-181, Task-183, Task-185, Task-186 |
| [Task-188](tasks/Task-188.md) | Exercise the recorded device plan through typed dispatch on a local peer | knx-editor / temporary operator broker | Task-026, Task-165, Task-166, Task-175, Task-183, Task-184, Task-185, Task-186, Task-187 |
| [Task-189](tasks/Task-189.md) | Bind the independent After comparison to the completed writer journal | knx-editor / temporary writer and independent readback | Task-026, Task-165, Task-180, Task-183, Task-186, Task-187, Task-188 |
| [Task-190](tasks/Task-190.md) | Connect the sealed device review to the foreground dispatcher | knx-editor / protected replacement host library | Task-022, Task-026, Task-165, Task-175, Task-181, Task-182, Task-183, Task-184, Task-185, Task-186, Task-187, Task-188, Task-189 |
| [Task-191](tasks/Task-191.md) | Preview the exact replacement and recovery text before the timed review | knx-editor / offline replacement preparation | Task-026, Task-168, Task-176, Task-183, Task-190 |
| [Task-192](tasks/Task-192.md) | Check the protected operator connection without starting a device review | knx-editor / temporary operator broker | Task-172, Task-178, Task-181, Task-183, Task-190, Task-191 |
| [Task-193](tasks/Task-193.md) | Verify the closed device writer transcript before independent image readback | knx-editor / independent image reader | Task-026, Task-180, Task-182, Task-183, Task-189, Task-190, Task-192 |
| [Task-194](tasks/Task-194.md) | Deliver one closed writer journal over the reviewed operator connection | knx-editor / temporary operator broker | Task-169, Task-181, Task-186, Task-187, Task-188, Task-190, Task-192, Task-193 |
| [Task-195](tasks/Task-195.md) | Pin the updated Windows compiler and paired OS facades for the reference host | knx-editor / poc/dca-host (C#/.NET) | Task-005, Task-009, Task-011, Task-012 |
| [Task-196](tasks/Task-196.md) | Connect a dedicated foreground command to one reviewed device session | knx-editor / temporary operator broker | Task-172, Task-181, Task-184, Task-187, Task-190, Task-192, Task-194 |
| [Task-197](tasks/Task-197.md) | Build and identify the foreground replacement tools from a pinned export | knx-editor / temporary operator broker | Task-165, Task-172, Task-176, Task-177, Task-191, Task-192, Task-194, Task-196 |
| [Task-198](tasks/Task-198.md) | Place a verified review in the protected store under the existing lock | knx-editor / temporary operator broker | Task-153, Task-167, Task-170, Task-172, Task-176, Task-183, Task-191, Task-196, Task-197 |
| [Task-199](tasks/Task-199.md) | Preserve the closed diagnostic endpoint after an operator comparison | knx-editor / temporary operator broker | Task-153, Task-167, Task-172, Task-178, Task-192, Task-196, Task-197, Task-198 |
| [Task-200](tasks/Task-200.md) | Prepare an additive local installer for the three replacement commands | knx-editor / temporary operator broker | Task-153, Task-177, Task-196, Task-197, Task-198, Task-199 |
| [Task-201](tasks/Task-201.md) | Trace the original MDT group menu availability query | knx-editor / DCA compatibility research | Task-005, Task-006, Task-008, Task-012, Task-140, Task-142, Task-144 |
| [Task-202](tasks/Task-202.md) | Trace the SDK address condition for the DCA fixture | knx-editor / DCA compatibility research | Task-005, Task-006, Task-008, Task-009, Task-011, Task-012, Task-140, Task-142, Task-144, Task-201 |
| [Task-203](tasks/Task-203.md) | Rehearse delayed operator input against the foreground deadline | knx-editor / temporary operator broker | Task-022, Task-026, Task-175, Task-182, Task-187, Task-190, Task-191, Task-194, Task-196, Task-197, Task-200 |
| [Task-204](tasks/Task-204.md) | Witness a routed WPF availability denial in an owned fixture | knx-editor / DCA compatibility research | Task-009, Task-011, Task-012, Task-195, Task-201, Task-202 |
| [Task-205](tasks/Task-205.md) | Check the original WPF availability query for side effects and suppressed failures | knx-editor / DCA compatibility research | Task-005, Task-006, Task-008, Task-012, Task-140, Task-142, Task-144, Task-201, Task-202, Task-204 |
| [Task-206](tasks/Task-206.md) | Identify how the original MDT window selects its commissioning view | knx-editor / DCA compatibility research | Task-005, Task-006, Task-008, Task-012, Task-140, Task-142, Task-144, Task-201, Task-205 |
| [Task-207](tasks/Task-207.md) | Trace startup references to the original main dialog content | knx-editor / DCA compatibility research | Task-005, Task-006, Task-008, Task-012, Task-140, Task-142, Task-144, Task-201, Task-205, Task-206 |
| [Task-208](tasks/Task-208.md) | Compare a switch observation selection with a released device readback | knx-editor / poc/product-download functional test | Task-022, Task-026, Task-173, Task-174, Task-179, Task-180, Task-182, Task-189, Task-193 |
| [Task-209](tasks/Task-209.md) | Check the expired private review and the two failed diagnostic records offline | knx-editor / temporary operator broker | Task-153, Task-167, Task-172, Task-178, Task-191, Task-192, Task-196, Task-197, Task-198, Task-199, Task-200 |
| [Task-210](tasks/Task-210.md) | Preserve an expired failed diagnostic and its unused replacement files | knx-editor / temporary operator broker | Task-153, Task-167, Task-172, Task-178, Task-191, Task-192, Task-196, Task-197, Task-198, Task-199, Task-200, Task-209 |
| [Task-211](tasks/Task-211.md) | Build and verify one additive package for the expired failure archive | knx-editor / temporary operator broker | Task-153, Task-177, Task-197, Task-198, Task-199, Task-200, Task-209, Task-210 |
| [Task-212](tasks/Task-212.md) | Rehearse the review deadline through the capture client and local HTTP server | knx-editor / temporary operator broker | Task-169, Task-187, Task-190, Task-194, Task-196, Task-203 |
| [Task-213](tasks/Task-213.md) | Check one expired review after successful diagnostic preservation | knx-editor / temporary operator broker | Task-153, Task-167, Task-172, Task-178, Task-191, Task-192, Task-196, Task-197, Task-198, Task-199, Task-200, Task-209, Task-210 |
| [Task-214](tasks/Task-214.md) | Preserve one expired review after a successful connection check | knx-editor / temporary operator broker | Task-153, Task-167, Task-172, Task-178, Task-191, Task-192, Task-196, Task-197, Task-198, Task-199, Task-200, Task-209, Task-210, Task-213 |
| [Task-215](tasks/Task-215.md) | Package the separate preservation helper for the expired successful review | knx-editor / temporary operator broker | Task-153, Task-177, Task-197, Task-198, Task-199, Task-200, Task-209, Task-210, Task-211, Task-213, Task-214 |
| [Task-216](tasks/Task-216.md) | Allow more review time for a new device replacement | knx-editor / temporary operator broker | Task-169, Task-187, Task-190, Task-194, Task-196, Task-203, Task-212 |
| [Task-217](tasks/Task-217.md) | Prepare a reversible local update for the longer review window | knx-editor / temporary operator broker | Task-197, Task-200, Task-214, Task-215, Task-216 |
| [Task-218](tasks/Task-218.md) | Preserve one stopped physical review before dispatch | knx-editor / temporary operator broker | Task-196, Task-214, Task-216, Task-217 |
| [Task-219](tasks/Task-219.md) | Package the stopped review preservation helper | knx-editor / temporary operator broker | Task-215, Task-218 |
| [Task-220](tasks/Task-220.md) | Bind stopped-program Device Control to the reviewed switch plan | knx-editor / poc/product-download | Task-026, Task-158, Task-165 |
| [Task-221](tasks/Task-221.md) | Preserve one interrupted allocation after independent recovery | knx-editor / temporary operator broker | Task-218, Task-219 |
| [Task-222](tasks/Task-222.md) | Check replacement journals against the Task-216 operation window | knx-editor / independent readback | Task-216 |
| [Task-223](tasks/Task-223.md) | Package the interrupted allocation archive helper | knx-editor / temporary operator broker | Task-219, Task-221 |
| [Task-224](tasks/Task-224.md) | Qualify the reversible Device Control host update | knx-editor / temporary operator broker | Task-217, Task-220, Task-221, Task-222, Task-223 |
| [Task-225](tasks/Task-225.md) | Qualify placement and diagnostic preservation for the corrected plan | knx-editor / temporary operator broker | Task-198, Task-199, Task-200, Task-220, Task-224 |
| [Task-226](tasks/Task-226.md) | Inspect the versioned host before exchange | knx-editor / temporary operator broker | Task-224 |
| [Task-227](tasks/Task-227.md) | Make the terminal handoff visible during device review | knx-editor / operator review page | Task-194, Task-216 |
| [Task-228](tasks/Task-228.md) | Combine protected validation with the connection diagnostic | knx-editor / operator workflow | Task-192, Task-196, Task-198, Task-225 |
| [Task-229](tasks/Task-229.md) | Preserve the refused Device Control review | knx-editor / temporary operator broker | Task-218, Task-220, Task-221, Task-225 |
| [Task-230](tasks/Task-230.md) | Qualify the refused Control review package | knx-editor / temporary operator broker | Task-223, Task-229 |
| [Task-231](tasks/Task-231.md) | Preserve an unused review that expired before diagnostic archival | knx-editor / temporary operator broker | Task-214, Task-229 |
| [Task-232](tasks/Task-232.md) | Qualify the unused review preservation package | knx-editor / temporary operator broker | Task-230, Task-231 |
| [Task-233](tasks/Task-233.md) | Preserve typed basic restart failures | knx-editor / temporary operator broker | Task-165, Task-220 |
| [Task-234](tasks/Task-234.md) | Preserve the uncertain restart review | knx-editor / temporary operator broker | Task-229, Task-231, Task-233 |
| [Task-235](tasks/Task-235.md) | Qualify the uncertain restart preservation package | knx-editor / temporary operator broker | Task-232, Task-234 |
| [Task-236](tasks/Task-236.md) | Qualify the reversible restart diagnostic host update | knx-editor / temporary operator broker | Task-226, Task-233 |
| [Task-237](tasks/Task-237.md) | Preserve the refused restart host review | knx-editor / temporary operator broker | Task-229, Task-234, Task-236 |
| [Task-238](tasks/Task-238.md) | Qualify the refused restart review package | knx-editor / temporary operator broker | Task-235, Task-237 |
| [Task-239](tasks/Task-239.md) | Preserve the restart target acknowledgement timeout | knx-editor / temporary operator broker | Task-234, Task-236, Task-237 |
| [Task-240](tasks/Task-240.md) | Qualify the restart timeout review package | knx-editor / temporary operator broker | Task-238, Task-239 |

## Project identity and repository workflow

| Task | Subject | Component | Dependencies |
|---|---|---|---|
| [Task-150](tasks/Task-150.md) | Record OpenKNX Studio identity and connect the authorized GitHub main workflow | Editor documentation and source repository | Explicit owner naming and publication instructions; no product gate unlocked |

## How to extend the backlog

Use [TASK-TEMPLATE.md](templates/TASK-TEMPLATE.md). Assign the next unused ID (Task-220), define exact requirements/tests/ownership and connect the dependency graph. Do not renumber completed or referenced tasks. Add protocol gaps to the fork, not as implementation shortcuts inside an editor or host task. Update the requirement traceability and affected phase gate.
