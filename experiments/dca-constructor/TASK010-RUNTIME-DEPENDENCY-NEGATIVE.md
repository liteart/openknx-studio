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
`PRODUCT_RUNTIME_DEPENDENCY_DENIED`. The named failure remains even if the
recorder fails. It never returns an alternative assembly or UI. If import
returns without the expected failure, the negative fails with
`PRODUCT_RUNTIME_DEPENDENCY_NEGATIVE_NOT_REACHED` before the DCA UI path.
Without the option, the existing loading path is unchanged.

### Distinguish the explicit call from a resolution callback

In the pinned Windows build `81fdd4da412eacfccf5d773d88a5381d88be6dba`,
both `LoadProductImportConverter` and the CLR resolution callback enter
`ResolveProductDependency`. The denial site prints the same loader label
for either caller. The callback records `PROJECT_RESOLVE requested=` first.
The label alone cannot establish which path ran.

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

## Required later Windows result

A fresh, qualified offline Windows session and the exact pinned dependency set
are still required. A later explicit original test may select the finite flag
through the existing supervised launcher. It must show the named CvNext denial
and its exact dependency identity, exit with failure, contain no
`DCA_UI_BEGIN`, no successful project/UI result, and no replacement control.
A pre-admission missing-input error or `NEGATIVE_NOT_REACHED` is a failed test,
not the desired runtime-dependency result.

Original SDK/vendor runtime, actual Windows loader behavior, UI absence after
an actual vendor failure, host/network isolation and hardware: NOT RUN.
No Windows host, ETS project, bus interface or manufacturer binary was accessed
or modified by this increment. Task010 acceptance and gates remain open.
