#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
DEMO_DIR="${REPO_ROOT}/website/demo"
TOOLS_DIR="${REPO_ROOT}/website/.tools"
OUT_DIR="${REPO_ROOT}/website/site/public/demo"
RUN_OPT=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-opt)
      RUN_OPT=0
      shift
      ;;
    --out-dir)
      if [[ $# -lt 2 ]]; then
        echo "error: --out-dir requires a path argument" >&2
        exit 1
      fi
      OUT_DIR="$2"
      shift 2
      ;;
    *)
      echo "error: unknown option: $1" >&2
      exit 1
      ;;
  esac
done

LOCK_FILE="${DEMO_DIR}/Cargo.lock"
if [[ ! -f "${LOCK_FILE}" ]]; then
  echo "error: missing ${LOCK_FILE}" >&2
  exit 1
fi

WASM_BINDGEN_VERSION="$(awk '
  $0 == "name = \"wasm-bindgen\"" { found = 1; next }
  found && $1 == "version" { gsub(/"/, "", $3); print $3; exit }
' "${LOCK_FILE}")"

if [[ -z "${WASM_BINDGEN_VERSION}" ]]; then
  echo "error: could not read wasm-bindgen version from ${LOCK_FILE}" >&2
  exit 1
fi

detect_platform() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}-${arch}" in
    Darwin-arm64) echo "darwin-arm64" ;;
    Darwin-x86_64) echo "darwin-x86_64" ;;
    Linux-x86_64) echo "linux-x86_64" ;;
    Linux-aarch64 | Linux-arm64) echo "linux-aarch64" ;;
    *)
      echo "error: unsupported platform: ${os}-${arch}" >&2
      exit 1
      ;;
  esac
}

PLATFORM="$(detect_platform)"

ensure_wasm_bindgen() {
  if command -v wasm-bindgen >/dev/null 2>&1; then
    local installed
    installed="$(wasm-bindgen --version | awk '{print $2}')"
    if [[ "${installed}" == "${WASM_BINDGEN_VERSION}" ]]; then
      command -v wasm-bindgen
      return
    fi
  fi

  local tool_dir="${TOOLS_DIR}/wasm-bindgen-${WASM_BINDGEN_VERSION}-${PLATFORM}"
  local bin="${tool_dir}/wasm-bindgen"
  if [[ -x "${bin}" ]]; then
    echo "${bin}"
    return
  fi

  local target
  case "${PLATFORM}" in
    darwin-arm64) target="aarch64-apple-darwin" ;;
    darwin-x86_64) target="x86_64-apple-darwin" ;;
    linux-x86_64) target="x86_64-unknown-linux-musl" ;;
    linux-aarch64) target="aarch64-unknown-linux-gnu" ;;
  esac

  local archive="wasm-bindgen-${WASM_BINDGEN_VERSION}-${target}.tar.gz"
  local url="https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/${archive}"
  local tmp_dir
  tmp_dir="$(mktemp -d)"
  echo "Downloading wasm-bindgen ${WASM_BINDGEN_VERSION} (${target})..." >&2
  curl -sSfL "${url}" -o "${tmp_dir}/${archive}"
  tar -xzf "${tmp_dir}/${archive}" -C "${tmp_dir}"
  mkdir -p "${tool_dir}"
  mv "${tmp_dir}/wasm-bindgen-${WASM_BINDGEN_VERSION}-${target}/wasm-bindgen" "${bin}"
  chmod +x "${bin}"
  rm -rf "${tmp_dir}"
  echo "${bin}"
}

BINARYEN_VERSION="123"

ensure_wasm_opt() {
  if command -v wasm-opt >/dev/null 2>&1; then
    command -v wasm-opt
    return
  fi

  local tool_dir="${TOOLS_DIR}/binaryen-${BINARYEN_VERSION}-${PLATFORM}"
  local bin="${tool_dir}/bin/wasm-opt"
  if [[ -x "${bin}" ]]; then
    echo "${bin}"
    return
  fi

  local target
  case "${PLATFORM}" in
    darwin-arm64) target="arm64-macos" ;;
    darwin-x86_64) target="x86_64-macos" ;;
    linux-x86_64) target="x86_64-linux" ;;
    linux-aarch64) target="aarch64-linux" ;;
  esac

  local archive="binaryen-version_${BINARYEN_VERSION}-${target}.tar.gz"
  local url="https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}/${archive}"
  local tmp_dir
  tmp_dir="$(mktemp -d)"
  echo "Downloading binaryen ${BINARYEN_VERSION} (${target})..." >&2
  curl -sSfL "${url}" -o "${tmp_dir}/${archive}"
  tar -xzf "${tmp_dir}/${archive}" -C "${tmp_dir}"
  mkdir -p "${tool_dir}"
  mv "${tmp_dir}/binaryen-version_${BINARYEN_VERSION}/bin" "${tool_dir}/bin"
  if [[ -d "${tmp_dir}/binaryen-version_${BINARYEN_VERSION}/lib" ]]; then
    mv "${tmp_dir}/binaryen-version_${BINARYEN_VERSION}/lib" "${tool_dir}/lib"
  fi
  chmod +x "${bin}"
  rm -rf "${tmp_dir}"
  echo "${bin}"
}

WASM_BINDGEN="$(ensure_wasm_bindgen)"
echo "Using wasm-bindgen: ${WASM_BINDGEN} ($(${WASM_BINDGEN} --version))"

echo "Building gpui-kit-ai-demo (profile: web, target: wasm32-unknown-unknown)..."
(cd "${DEMO_DIR}" && RUSTFLAGS="${RUSTFLAGS:+${RUSTFLAGS} }-C link-arg=-zstack-size=8388608" cargo build --locked --target wasm32-unknown-unknown --profile web)

WASM_INPUT="${DEMO_DIR}/target/wasm32-unknown-unknown/web/gpui_kit_ai_demo.wasm"
mkdir -p "${OUT_DIR}"

echo "Running wasm-bindgen..."
"${WASM_BINDGEN}" \
  --target web \
  --no-typescript \
  --out-dir "${OUT_DIR}" \
  --out-name gpui_kit_ai_demo \
  "${WASM_INPUT}"

WASM_OUT="${OUT_DIR}/gpui_kit_ai_demo_bg.wasm"
if [[ "${RUN_OPT}" -eq 1 ]]; then
  WASM_OPT="$(ensure_wasm_opt)"
  echo "Running wasm-opt: ${WASM_OPT}..."
  "${WASM_OPT}" -Oz \
    --enable-bulk-memory \
    --enable-reference-types \
    --enable-nontrapping-float-to-int \
    --enable-sign-ext \
    --enable-mutable-globals \
    --enable-multivalue \
    --enable-simd \
    "${WASM_OUT}" \
    -o "${WASM_OUT}"
fi

cp "${DEMO_DIR}/demo.html" "${OUT_DIR}/demo.html"

RAW_BYTES="$(wc -c < "${WASM_OUT}" | tr -d ' ')"
GZIP_BYTES="$(gzip -c "${WASM_OUT}" | wc -c | tr -d ' ')"
echo "Built ${WASM_OUT}"
echo "  raw:  $(awk -v b="${RAW_BYTES}" 'BEGIN { printf "%.2f MiB (%d bytes)", b/1048576, b }')"
echo "  gzip: $(awk -v b="${GZIP_BYTES}" 'BEGIN { printf "%.2f MiB (%d bytes)", b/1048576, b }')"
