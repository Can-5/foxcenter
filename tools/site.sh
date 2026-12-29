#!/usr/bin/env bash
# Writes the catalog into the web page's data file: tools/site.sh
set -euo pipefail
cd "$(dirname "$0")/.."
{
  printf '// Written by tools/site.sh from catalog/. Do not edit.\nconst KATALOG = '
  jq --sort-keys --slurp 'sort_by(.id) | map({id, aciklama, kategori, dil, etiketler, kurulum, komutlar, dagitimlar, surum: .dogrulama.surum_sabit})' catalog/*.json
  printf ';\n'
} > docs/katalog.js
