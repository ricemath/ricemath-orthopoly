# Milestone ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL: orthopoly: Ada and Fortran accept uncertain numbers under the same name, COBOL has _u calls

- ORTHOPOLY-UNCERTAIN-03-C-ABI | orthopoly: C functions with _u for numbers with an uncertainty | none (closed without a recorded merge)
  - ORTHOPOLY-UNCERTAIN-02-RUST-U-FUNCTIONS | orthopoly: Rust functions with _u take and return numbers with an uncertainty | 96ca9e079aa4e30bf7531fc1fe2e3b18eadd88ad
    - ORTHOPOLY-UNCERTAIN-01-PLAIN-CALLS-PINNED | orthopoly: a test pins the plain signatures and results, and a table lists the functions, limits and seams for uncertain numbers | 3b57be8b8230df3c6c1bfd22d3f3b6ab58544d7f
  - ORTHOPOLY-UNCERTAIN-03-C-ABI-1 | orthopoly: implement the optional C uncertainty ABI and propagation functions | 756928b8c6b1af6dd9be17e301e860d03a63458d
  - ORTHOPOLY-UNCERTAIN-03-C-ABI-2 | orthopoly: expose measured C calls in both precisions and verify compatibility | 36c2dcedb73120478d2f2ae17e5d6b33d829d053
  - ORTHOPOLY-UNCERTAIN-03-C-ABI-3 | orthopoly: ship the optional C header and document uncertainty calls | 10fb9df8f2bab97e9f55e0add78e5bfe16de3a5c
- ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL-1 | orthopoly: Add Ada measured overloads and uncertainty notes | df93d1d383c30d4d2342bd054b6eef7e3ea206db
- ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL-2 | orthopoly: Add Fortran measured generics and uncertainty notes | none (closed without a recorded merge)
  - ORTHOPOLY-FORTRAN-MODULE-OVER-THE-C-LIBRARY | ORTHOPOLY-FORTRAN-MODULE-OVER-THE-C-LIBRARY: the Fortran module that the earlier task did not deliver | 624fc1f680b159518d2824a2a37905bedf01cffc
  - ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL-2-1 | orthopoly: Add plain Fortran module with iso_c_binding bindings | e8a9708d2eb2ae486844bd5dad3836103689298b
  - ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL-2-2 | orthopoly: Add Fortran measured generics and uncertainty notes | 8a3bb56357ec4813c261f0dc681ebad74b47bd42
- ORTHOPOLY-UNCERTAIN-06-ADA-FORTRAN-COBOL-3 | orthopoly: Add COBOL -U calls and verify all present bindings | 0918989c947b78c6677edbe43027710e477c45dc
