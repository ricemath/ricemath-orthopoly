Implement the JavaScript wrapper, declarations, and package metadata for the existing Wasm ABI.
Read the repository plan and ABI first; keep the implementation within the three task files.
Validate integer, length, and family arguments before Wasm calls; free all temporary buffers.
Run the requested Node checks and the repository gate, recording results here for the launcher.
Confirmed Node 22 is installed; initial import check fails with ERR_MODULE_NOT_FOUND as expected before implementation. Wasm release build started; ABI uses selector dispatch and shared result/error buffers.
- 2026-11-30T09:06:25Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ca2d022218e347bc9ae37daef7f562e4.md.
Implemented table-driven interfaces, shared error decoding, allocation cleanup, declarations, and private package metadata. Next: run the exact smoke check and error checks against the release module.
