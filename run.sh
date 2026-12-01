#!/usr/bin/env bash
set -e

git pull --ff-only

cargo run --bin ragnarok-client --release
