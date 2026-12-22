#!/usr/bin/env bash
# Regenera packaging/flatpak/cargo-sources.json a partir do Cargo.lock.
#
#   packaging/flatpak-sources.sh
#
# O build do Flatpak não tem rede: cada crate aparece ali com seu checksum. Rode este script
# sempre que o Cargo.lock mudar. Requer python3 com o módulo venv e acesso à rede.
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py \
  -o "$tmp/generator.py"
python3 -m venv "$tmp/venv"
"$tmp/venv/bin/pip" install --quiet aiohttp tomlkit PyYAML
"$tmp/venv/bin/python" "$tmp/generator.py" Cargo.lock -o packaging/flatpak/cargo-sources.json
echo "gerado: packaging/flatpak/cargo-sources.json"
