#!/bin/sh
# Source-backed OCS vocabulary and rendered-text verification gate.
set -eu

cd "$(dirname "$0")/.."
REPO=$(pwd)
DICT="$REPO/scripts/run-ocs-dict.sh"

"$DICT" lint "$REPO/game-vocabulary.tsv"
python3 "$REPO/scripts/check_ocs_vocabulary.py"

cargo test --lib lang::corpus::write_gate_corpus --quiet
"$DICT" check-text "$REPO/target/lang-corpus.txt" \
    --summary --max-unknown 0 "$@"

python3 "$REPO/scripts/extract_ocs_source_text.py" > "$REPO/target/source-text.txt"
"$DICT" check-text "$REPO/target/source-text.txt" \
    --allow "$REPO/web/ocs-source-allow.txt" \
    --summary --max-unknown 0 "$@"

python3 "$REPO/scripts/extract_page_text.py" > "$REPO/target/page-text.txt"
exec "$DICT" check-text "$REPO/target/page-text.txt" \
    --allow "$REPO/web/ocs-page-allow.txt" \
    --summary --max-unknown 0 "$@"
