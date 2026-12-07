# demand-e8acce26 notes
Plan: make wasm/js an npm package: package.json fields, load() with no arg loads orthopoly.wasm next to the .js, wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC), test wasm/tests/package.mjs.
Why: owner order 2026-12-07; nothing is published.
- wrote README, npm.yml, package.mjs; package.mjs passes 4/4 in 1.7 s; next: check-types, tsc lint, workflow pin check, gate
- docs/wasm.md updated (no longer private); running full gate
