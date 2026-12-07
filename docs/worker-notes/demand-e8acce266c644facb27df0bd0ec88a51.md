# demand-e8acce26 notes
Plan: make wasm/js an npm package: package.json fields, load() with no arg loads orthopoly.wasm next to the .js, wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC), test wasm/tests/package.mjs.
Why: owner order 2026-12-07; nothing is published.
- wrote README, npm.yml, package.mjs; package.mjs passes 4/4 in 1.7 s; next: check-types, tsc lint, workflow pin check, gate
- docs/wasm.md updated (no longer private); running full gate
- 2026-12-07T23:10:03Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e8acce266c644facb27df0bd0ec88a51.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/orthopoly.d.ts, wasm/js/orthopoly.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:11:04Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e8acce266c644facb27df0bd0ec88a51.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/orthopoly.d.ts, wasm/js/orthopoly.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:12:04Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e8acce266c644facb27df0bd0ec88a51.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/orthopoly.d.ts, wasm/js/orthopoly.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
