#!/bin/sh
# Offline developer check only. Use dedicated build directories and provisioned sources.
set -eu
: "${PLAN_BUILD:?absolute isolated build directory}"
: "${PLAN_FORK:?absolute path to the reviewed local fork worktree}"
: "${PLAN_SIM:?absolute path to the Task-158 standalone simulator}"
: "${KNXPROD_GLASS_LITE_FIXTURE:?absolute path to the registered archive}"
export LC_ALL=C
cd "$(dirname "$0")/.."
export PLAN_FORK_REVISION=a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0
test "$(git -C "$PLAN_FORK" rev-parse HEAD)" = "$PLAN_FORK_REVISION"
test -z "$(git -C "$PLAN_FORK" status --porcelain --untracked-files=all)"
# Task-158 standalone tree, including its exact independent lockfile.
sim_hash=$(
  cd "$PLAN_SIM"
  (find src -type f -name '*.rs' -print | sort | xargs shasum -a 256
   shasum -a 256 Cargo.toml Cargo.lock) | shasum -a 256
)
test "${sim_hash%% *}" = 2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138
cargo build --lib --locked --offline --no-default-features --target-dir "$PLAN_BUILD/target"
cargo build --lib --locked --offline --manifest-path "$PLAN_FORK/Cargo.toml" \
  --no-default-features --features dpt,experimental-management-writes --target-dir "$PLAN_BUILD/fork"
cargo build --lib --locked --offline --manifest-path "$PLAN_SIM/Cargo.toml" --target-dir "$PLAN_BUILD/sim"
set -- "$PLAN_BUILD"/target/debug/deps/libknust-*.rlib
test "$#" -eq 1 && test -f "$1" || exit 1
rustfmt --edition 2024 --check plan-proof/peer.rs
rustc --test --edition 2024 -Dwarnings plan-proof/peer.rs -o "$PLAN_BUILD/peer" \
  --extern knust_types="$1" \
  --extern knust="$PLAN_BUILD/fork/debug/libknust.rlib" \
  --extern knx_sim="$PLAN_BUILD/sim/debug/libknx_sim.rlib" \
  --extern knx_selected_product_parser="$PLAN_BUILD/target/debug/libknx_selected_product_parser.rlib" \
  -L dependency="$PLAN_BUILD/fork/debug/deps" \
  -L dependency="$PLAN_BUILD/sim/debug/deps" \
  -L dependency="$PLAN_BUILD/target/debug/deps"
"$PLAN_BUILD/peer"
