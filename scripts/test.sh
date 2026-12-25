#!/usr/bin/env bash
# Unit tests.
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
cd "$(dirname "$0")/../contracts/freeze" || exit 1
cargo test -j3
