#!/usr/bin/env bash
# Regenerates src/apis, src/models and docs/ from the OpenAPI spec.
# Needs Node (npx) and a JDK 11+. src/lib.rs, src/client.rs and Cargo.toml are hand-written and kept.
set -euo pipefail
cd "$(dirname "$0")/.."
# Fetch the latest spec: the linkyhub-openapi repo first, the live API as a fallback.
curl -fsSL https://raw.githubusercontent.com/linky-hub/linkyhub-openapi/main/openapi.json -o spec/openapi.json \
  || curl -fsSL https://linkyhub.net/api/v3/openapi.json -o spec/openapi.json
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
node scripts/prepare-spec.js spec/openapi.json "$tmp/spec.json"
npx -y @openapitools/openapi-generator-cli generate -i "$tmp/spec.json" -g rust -o "$tmp/out" \
  --global-property apiTests=false,modelTests=false \
  --additional-properties=packageName=linkyhub,library=reqwest,supportMiddleware=true,supportAsync=true,hideGenerationTimestamp=true
rm -rf src/apis src/models docs
cp -R "$tmp/out/src/apis" "$tmp/out/src/models" src/
cp -R "$tmp/out/docs" docs
