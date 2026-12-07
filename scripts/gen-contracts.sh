#!/usr/bin/env bash
# Generate the contract types from contracts/v1 (ARCH-D1, migration M1b). Committed output; CI runs --check.
#
#   scripts/gen-contracts.sh           regenerate in place
#   scripts/gen-contracts.sh --check   regenerate into a temp dir and fail on any difference (drift check)
#
# Pinned generators (change only in a reviewed PR, then regenerate):
#   Rust:   cargo-typify 0.8.0        (cargo install cargo-typify --version 0.8.0 --locked)
#   Python: datamodel-code-generator  (scripts/contract-gen/requirements.lock, via uv), --formatters builtin
# Rust output is formatted with the pinned toolchain's rustfmt (rust-toolchain.toml).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CHECK=0
[[ "${1:-}" == "--check" ]] && CHECK=1
TYPIFY_VERSION="0.8.0"
SCHEMAS=(manifest lake-manifest dataset-schema)

RUST_OUT="$ROOT/crates/headland-contract/src/generated"
PY_PKG="$ROOT/sdk/python/src/headland_contract"
if [[ $CHECK == 1 ]]; then
  TMP="$(mktemp -d)"
  RUST_OUT="$TMP/rust"
  PY_PKG="$TMP/py"
fi
mkdir -p "$RUST_OUT" "$PY_PKG/models" "$PY_PKG/contract/v1/vectors" "$PY_PKG/registers"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK" ${TMP:+"$TMP"}' EXIT

have="$(cargo typify --help >/dev/null 2>&1 && cargo install --list | sed -n 's/^cargo-typify v\([0-9.]*\):$/\1/p')"
if [[ "$have" != "$TYPIFY_VERSION" ]]; then
  echo "need cargo-typify $TYPIFY_VERSION (have: ${have:-none}): cargo install cargo-typify --version $TYPIFY_VERSION --locked" >&2
  exit 2
fi

for s in "${SCHEMAS[@]}"; do
  mod="${s//-/_}"
  # Rust
  # cargo-typify cannot express if/then/else: it gets a copy without them (the parse_* entry points enforce them).
  python3 -I "$ROOT/scripts/contract-gen/strip_conditionals.py" "$ROOT/contracts/v1/$s.schema.json" "$WORK/$s.schema.json"
  cargo typify "$WORK/$s.schema.json" -o "$RUST_OUT/$mod.rs" >/dev/null
  rustfmt --edition 2024 "$RUST_OUT/$mod.rs"
  # Python (pydantic v2)
  uv run -q --no-project --python 3.12 --with-requirements "$ROOT/scripts/contract-gen/requirements.lock" \
    datamodel-codegen --input "$ROOT/contracts/v1/$s.schema.json" --input-file-type jsonschema \
    --output-model-type pydantic_v2.BaseModel --target-python-version 3.12 --use-standard-collections \
    --use-union-operator --field-constraints --disable-timestamp --formatters builtin \
    --base-class headland_contract.base.ContractModel \
    --output "$PY_PKG/models/$mod.py" 2>/dev/null
done
printf '"""Generated from contracts/v1 by scripts/gen-contracts.sh. Do not edit."""\n' > "$PY_PKG/models/__init__.py"

# The Python package ships the schemas and vectors it was generated from.
cp "$ROOT"/contracts/v1/*.schema.json "$PY_PKG/contract/v1/"
cp "$ROOT"/contracts/v1/vectors/*.json "$PY_PKG/contract/v1/vectors/"
# ... and Headland's platform registers (M2b; the Rust crate include_str!s the same files).
cp "$ROOT"/catalogue/licences.yaml "$ROOT"/catalogue/gdpr.yaml "$PY_PKG/registers/"

if [[ $CHECK == 1 ]]; then
  rc=0
  diff -r "$RUST_OUT" "$ROOT/crates/headland-contract/src/generated" || rc=1
  diff -r "$PY_PKG/models" "$ROOT/sdk/python/src/headland_contract/models" || rc=1
  diff -r "$PY_PKG/contract" "$ROOT/sdk/python/src/headland_contract/contract" || rc=1
  diff -r "$PY_PKG/registers" "$ROOT/sdk/python/src/headland_contract/registers" || rc=1
  if [[ $rc != 0 ]]; then
    echo "generated contract types or packaged files are stale: run scripts/gen-contracts.sh and commit" >&2
    exit 1
  fi
  echo "generated contract types match contracts/v1"
fi
