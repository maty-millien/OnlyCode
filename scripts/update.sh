#!/usr/bin/env sh
set -eu

echo "Updating Rust"
rustup update

echo "Updating cargo tools"
command -v cargo-upgrade >/dev/null || cargo install cargo-edit
cargo install-update -a

echo "Updating dependencies"
cargo upgrade --incompatible
cargo update

scripts/ci.sh

echo "Running cargo audit"
cargo audit
