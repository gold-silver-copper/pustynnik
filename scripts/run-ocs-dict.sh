#!/bin/sh
set -eu

REPO=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)

if [ -n "${OCS_DICT:-}" ]; then
    exec "$OCS_DICT" "$@"
fi

if command -v ocs-dict >/dev/null 2>&1; then
    exec ocs-dict "$@"
fi

OCS_WORKSPACE=${OCS_WORKSPACE:-"$REPO/../church-slavonic"}
LOCAL_BINARY="$OCS_WORKSPACE/target/debug/ocs-dict"
if [ -x "$LOCAL_BINARY" ]; then
    exec "$LOCAL_BINARY" "$@"
fi

if [ -f "$OCS_WORKSPACE/Cargo.toml" ]; then
    exec cargo run --quiet \
        --manifest-path "$OCS_WORKSPACE/Cargo.toml" \
        -p old-church-slavonic-dictionary --bin ocs-dict -- "$@"
fi

echo "ocs-dict was not found; set OCS_DICT or OCS_WORKSPACE" >&2
exit 2
