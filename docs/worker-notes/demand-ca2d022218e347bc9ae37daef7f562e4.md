Implement the JavaScript wrapper, declarations, and package metadata for the existing Wasm ABI.
Read the repository plan and ABI first; keep the implementation within the three task files.
Validate integer, length, and family arguments before Wasm calls; free all temporary buffers.
Run the requested Node checks and the repository gate, recording results here for the launcher.
Confirmed Node 22 is installed; initial import check fails with ERR_MODULE_NOT_FOUND as expected before implementation. Wasm release build started; ABI uses selector dispatch and shared result/error buffers.
