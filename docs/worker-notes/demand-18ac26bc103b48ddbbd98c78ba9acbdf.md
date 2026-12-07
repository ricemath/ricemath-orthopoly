# demand-18ac26bc
Fix review finding: prettier --check fails on excel/tools/addin.mjs.
Plan: run prettier --write on that file, run gate, commit.
- prettier --write on excel/tools/addin.mjs (line wrap only); next: run gate
