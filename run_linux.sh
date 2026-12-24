#!/usr/bin/env bash
set -euo pipefail

if [[ "$(uname -s)" != "Linux" ]]; then
    echo "run_linux.sh must be run on Linux" >&2
    exit 1
fi

host_target="$(rustc -vV | sed -n 's/^host: //p')"
if [[ -z "$host_target" ]]; then
    echo "Could not determine the Rust host target" >&2
    exit 1
fi

cargo run \
    --target "$host_target" \
    --no-default-features \
    --features desktop \
    -- "$@"
