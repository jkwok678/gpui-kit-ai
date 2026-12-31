#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DEMO_DIR="${REPO_ROOT}/website/demo"
OUT_DIR="${REPO_ROOT}/website/site/public/demo"
RUN_OPT=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-opt) RUN_OPT=0; shift ;;
    --out-dir) OUT_DIR="$2"; shift 2 ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done

# Allow pre-downloaded local tools in website/.tools if not installed globally.
for dir in "${REPO_ROOT}"/website/.tools/* "${REPO_ROOT}"/website/.tools/*/bin; do
  [[ -d "${dir}" ]] && PATH="${dir}:${PATH}"
done

NEEDED_BINDGEN="$(awk '$0=="name = \"wasm-bindgen\""{f=1;next} f&&$1=="version"{gsub(/"/,"",$3);print $3;exit}' "${DEMO_DIR}/Cargo.lock")"
if ! command -v wasm-bindgen >/dev/null 2>&1 || [[ "$(wasm-bindgen --version | awk '{print $2}')" != "${NEEDED_BINDGEN}" ]]; then
  echo "error: wasm-bindgen ${NEEDED_BINDGEN} is required (cargo install wasm-bindgen-cli --version ${NEEDED_BINDGEN})" >&2
  exit 1
fi

# Omit --locked so bumping the root crate version in Cargo.toml never breaks the demo build.
(cd "${DEMO_DIR}" && RUSTFLAGS="${RUSTFLAGS:+${RUSTFLAGS} }-C link-arg=-zstack-size=8388608" \
  cargo build --target wasm32-unknown-unknown --profile web)

mkdir -p "${OUT_DIR}"
wasm-bindgen --target web --no-typescript --out-dir "${OUT_DIR}" --out-name gpui_kit_ai_demo \
  "${DEMO_DIR}/target/wasm32-unknown-unknown/web/gpui_kit_ai_demo.wasm"

WASM_OUT="${OUT_DIR}/gpui_kit_ai_demo_bg.wasm"
if [[ "${RUN_OPT}" -eq 1 ]]; then
  if ! command -v wasm-opt >/dev/null 2>&1; then
    echo "error: wasm-opt is required (install binaryen or pass --no-opt)" >&2
    exit 1
  fi
  # Explicit Chrome-safe features; --all-features emits compact imports Chrome rejects.
  wasm-opt -Oz \
    --enable-bulk-memory --enable-reference-types --enable-nontrapping-float-to-int \
    --enable-sign-ext --enable-mutable-globals --enable-multivalue --enable-simd \
    "${WASM_OUT}" -o "${WASM_OUT}"
fi

cp "${DEMO_DIR}/demo.html" "${OUT_DIR}/demo.html"
printf 'Built %s (raw: %s bytes, gzip: %s bytes)\n' \
  "${WASM_OUT}" "$(wc -c < "${WASM_OUT}" | tr -d ' ')" "$(gzip -c "${WASM_OUT}" | wc -c | tr -d ' ')"
