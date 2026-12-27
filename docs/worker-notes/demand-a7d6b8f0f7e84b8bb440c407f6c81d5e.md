Plan: make Family enum an enum.IntEnum shared by ctypes and pyo3 layers; add tests in both layers, stub ast test; changelog line. Run only focused tests (no full gate).
06:09:32 edit rules.rs: drop pyclass Family, use IntEnum from _family.py, extract i32
06:09:41 rules.rs edited; building wheel with maturin (offline) to tmp target
06:10:08 wheel built ok; fmt ok; building capi lib for ctypes deps
