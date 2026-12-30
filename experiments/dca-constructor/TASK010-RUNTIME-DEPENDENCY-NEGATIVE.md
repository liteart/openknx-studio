# Task010 late explicit import dependency denial

Base: editor `3115765ec4a13ff51ec58a51ce5bccef6975c857`. Task009 and
Task011 are accepted predecessors; Task010 has no phase gate. This increment
prepares one missing-runtime-dependency negative. It does not close Task010.

## Observed route and test boundary

The existing private successful Windows log
`private/evidence/task010-sdk-wrapper/iteration01/run-dca012a13301/original.log`
records DotNetZip loading directly from the staged directory, followed by an
after-load audit. An `AssemblyResolve` handler cannot deny a dependency that
the CLR already found through normal LoadFrom probing. No DotNetZip resolver
interception or isolation is claimed here.

The existing product import explicitly calls `LoadProductImportConverter`,
which invokes the pinned `ResolveProductDependency` path for
`Knx.Ets.CvNext, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159`.
This is a genuine late import dependency, but an explicit owned import loader,
not an observed CLR resolution callback. The selected original dependency hash
and input requirements remain unchanged.

The finite diagnostic option `--runtime-dependency-negative cvnext` is accepted
only with `original-sdk-product-store-fixture`. After the normal exact-profile
check, and before `Assembly.LoadFrom`, it latches rejection, records the exact
identity and throws `FileNotFoundException` with code
`PRODUCT_RUNTIME_DEPENDENCY_DENIED`. Ordinary recorder failures preserve
this denial. Critical faults propagate. The guard never returns an
alternative assembly or UI. If import
returns without the expected failure, the negative fails with
`PRODUCT_RUNTIME_DEPENDENCY_NEGATIVE_NOT_REACHED` before the DCA UI path.
Without the option, the existing loading path is unchanged.

### Distinguish the explicit call from a resolution callback

In the pinned Windows build `81fdd4da412eacfccf5d773d88a5381d88be6dba`,
both `LoadProductImportConverter` and the CLR resolution callback enter
`ResolveProductDependency`. The denial site prints the same loader label
for either caller. The callback records `PROJECT_RESOLVE requested=` first.
The label alone cannot establish which path ran.

The producer correction based on editor
`60c702a64c9553badbcd2440c020f3d4cedd40b1` passes a bounded
`ProductDependencyLoader` enum from each caller. The explicit call retains
exactly `loader=EXPLICIT_IMPORT_LOADER`. The resolution callback uses
`loader=ASSEMBLY_RESOLVE`. Both selected negatives latch rejection before
recording and preserve the same named `FileNotFoundException` on an
ordinary recorder failure. Unknown enum values latch rejection and throw
`PRODUCT_DEPENDENCY_LOADER_ORIGIN` before loading or recording an origin.
No caller supplies a loader-label string. Positive records, admission,
aliases, selection and UI guards are unchanged. The attribution wrapper
delegates the exact-match decision and named denial to
`ProductRuntimeDependencyNegative.BeforeLoad` in `ConstructorProbe.cs`.

The correction does not alter the frozen Windows build or reinterpret its
old label. The initial checks used project-owned code on macOS.

```sh
python3 -IB -m unittest discover -s experiments/dca-constructor -p 'test_runtime_dependency_negative.py'
git diff --check
```

The initial three local tests passed. The extracted policies compiled and executed through
local PowerShell/Roslyn with C# 5 and warnings as errors. They check both
normal origins, both exact negative records and named failures, recorder
failure, and eight unknown-origin cases. Wiring checks bind the two typed
call sites and require denial after profile validation and before loading.
Those checks did not exercise an original dependency or a CLR callback.

### Standalone recorder-failure correction

The first owned Windows origin proof compiled successfully with the pinned
C# 5/.NET Framework 4.8 profile, then failed its strict result check.
The separately hash-checked `OriginProof.exe` was 10,240 bytes with SHA-256
`f215414b8b47ea09a1210e2468c752e9172df0264e20b7ab1e75a79a292e133f`.
It exited `-532462766`, emitted no stdout and emitted 217 stderr bytes.
The private diagnostic identified an unhandled recorder exception in the
old `ProductRuntimeDependencyNegative.BeforeLoad` call. The proof had
not reached its success markers. No vendor code ran.

The old helper tried to replace a recorder exception by throwing the named
denial in `finally`. The standalone failure demonstrates that this cannot
be relied on when the recorder exception has no matching outer handler.
The local PowerShell-hosted proof had passed and did not establish the
standalone behavior. The observations do not isolate the effect of the
runtime version.

The shared `ProductRuntimeDependencyNegative.BeforeLoad` now contains ordinary
recorder failure with an explicit typed catch and throws the named denial
afterward. It no longer relies on `finally` to replace an unhandled exception.
`OutOfMemoryException`, `StackOverflowException`, `ThreadAbortException` and
`AccessViolationException` are rethrown. Critical failures are not converted
into an ordinary dependency diagnosis. Recorder details are not logged or
attached to the named denial.

Both typed loader origins delegate to this corrected helper. The wrapper
continues to latch rejection before recording and rejects unknown origins.
It contains no duplicated exact-match predicate or diagnostic catch. The
shared-file edit is confined to this helper's denial body.

The proof retains the direct shared-helper recorder-failure case that failed
on Windows and both origin recorder-failure cases. These catch only the
required named exception. Separate synthetic checks require critical recorder
exceptions to retain their exact object identity. No outer recorder catch was
added to the named-denial cases. A source regression check binds wrapper
delegation and the catch-before-denial structure. The updated four local tests
pass using PowerShell/Roslyn C# 5.

The corrected, independently compiled Windows proof also passed on
2026-12-30. Its source was regenerated from the shared class, the two
typed origins and the test entry point. Windows PowerShell 5.1 in
Session 0 verified the four staged inputs before building. The proof
returned both expected markers with exit 0 and empty stderr. Both
original entry guards refused. The existing 217-case Session 0 record
was byte-identical to the previous build. See the
[Task-010 record](../../tasks/Task-010.md) for the source and evidence
pins. Synthetic exceptions do not test real stack exhaustion or native
faults. Original activation and actual CLR callback delivery remain
unverified for the corrected source.

The [offline comparison](audit_guest_run.py) excludes the 45 verified
input pins and checks every remaining line containing the converter name
or SHA-256, ignoring case for detection. For the negative, only the exact
denial is admissible. For an edit, only the exact audit and resolved lines
in that order are admissible. A competing request, policy record or other
mention makes this profile inconclusive. Missing or altered logs can never
prove that the callback was absent. The earlier
[Source39 import failure](../../docs/DCA-SDK-PROJECT-WRAPPER.md#original-schema-target-version-dependency-task011-source40)
records a real request for the same identity on a different build. Keep
that observation separate from the controlled conversion denial.

## Checks actually executed

On macOS arm64:

- `python3 -m unittest discover -s experiments/dca-constructor -p test_runtime_dependency_negative.py`:
  PASS, two tests. The first compiles and runs the extracted owned policy with
  the local PowerShell/Roslyn C#5 compiler: normal mode, near identities,
  version/token mismatch, exact named denial and recorder failure. The second
  checks source wiring, pin consistency, denial ordering and the pre-UI guard.
- The existing private `compile-product-import03.ps1` was run with the assigned
  worktree and the pinned references from
  `private/evidence/task148-clean-host/references`: PASS for full host, launcher
  and owned fixtures compilation with C#5/.NET48 references; two PowerShell
  files parsed. This is compilation only, not Windows runtime evidence.
- `git diff --check`: PASS.

The first local policy-test attempt used the installed Mono binary, which
failed with `Bad CPU type in executable` before compilation. It was replaced
by the available native PowerShell/Roslyn path. A separate attempted Add-Type
full-host compile could not locate the reference metadata correctly; the
existing descriptor-based Roslyn compilation with exact reference pins then
passed. Neither failed tool attempt ran the host or vendor code.

## Original Windows acceptance condition

The supervised launcher must use a qualified offline Windows session and
the exact pinned dependency set. The test must show the named CvNext denial
and its exact dependency identity, exit with failure, contain no
`DCA_UI_BEGIN`, no successful project/UI result, and no replacement control.
A pre-admission missing-input error or `NEGATIVE_NOT_REACHED` is a failed test,
not the desired runtime-dependency result.

The initial increment was local only. On 2026-12-30 the separately
authorized [03c observation](TASK010-GUEST-OBSERVATION.md#observed-converter-denial-in-03c)
met the named dependency condition on the frozen Windows build. It
also exposed a second refusal during partial project disposal. The
dependency remained on disk throughout. This establishes one controlled
pre-load denial. Actual CLR callback delivery, original execution with
the later typed-origin change and hardware access were not tested.
