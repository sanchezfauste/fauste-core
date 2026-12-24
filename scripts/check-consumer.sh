#!/usr/bin/env bash
# Builds and runs a small application that uses the crates by git, as the
# Fauste applications do, and checks where the patched libraries come from:
# with no patch line at all, and with the one README.md documents.
#
#   scripts/check-consumer.sh              # the current commit of this clone
#   scripts/check-consumer.sh <url> <tag>  # a published release
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
if [[ $# -eq 2 ]]; then
  source="git = \"$1\", tag = \"$2\""
elif [[ $# -eq 0 ]]; then
  source="git = \"file://${root}\", rev = \"$(git -C "${root}" rev-parse HEAD)\""
else
  echo "usage: check-consumer.sh [<url> <tag>]" >&2
  exit 2
fi

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
mkdir "${work}/src"
cp "${root}/rust-toolchain.toml" "${work}/"

cat > "${work}/src/main.rs" <<'RS'
use fc_backends::AudioBackend;

fn main() {
    let backend = fc_backends::OfflineBackend::new();
    let _device = backend.add_device("main", 2);
    let devices = backend.enumerate_devices().expect("the offline devices");
    assert_eq!(devices.len(), 1);
    assert_eq!(fc_dsp::loudness::gating_block_frames(48_000), 19_200);
    assert!(fc_decode::FileDecoder::open(std::path::Path::new("missing.wav")).is_err());
    println!("the application runs");
}
RS

manifest() {
  cat <<TOML
[package]
name = "consumer"
version = "0.0.0"
edition = "2024"

[dependencies]
fc-backends = { ${source} }
fc-decode = { ${source} }
fc-dsp = { ${source} }
TOML
}

# origin <crate>: "git" or "registry", from the resolved packages.
origin() {
  cargo metadata --manifest-path "${work}/Cargo.toml" --format-version 1 \
    | jq -r --arg name "$1" '.packages[] | select(.name == $name) | .source | split("+")[0]'
}

expect() {
  local found
  found="$(origin "$1")"
  if [[ "${found}" != "$2" ]]; then
    echo "$1 comes from '${found}', expected '$2'" >&2
    exit 1
  fi
}

echo "== without the patch line"
manifest > "${work}/Cargo.toml"
cargo run --quiet --manifest-path "${work}/Cargo.toml"
expect opus-decoder git
expect symphonia-format-mkv registry

echo "== with the patch line"
{
  manifest
  printf '\n[patch.crates-io]\nsymphonia-format-mkv = { %s }\n' "${source}"
} > "${work}/Cargo.toml"
cargo run --quiet --manifest-path "${work}/Cargo.toml"
expect opus-decoder git
expect symphonia-format-mkv git
echo "consumer: ok"
