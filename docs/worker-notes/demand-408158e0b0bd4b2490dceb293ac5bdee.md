I will inspect the retained lint implementation and restore the required Excel gate check.
I will preserve the existing acceptance criteria and avoid Rust library changes.
I will run focused prerequisite and lint regression tests, plus the complete lint script.
The full gate is reserved for factory validation under this session's explicit limit.
Reproduced the stale skip-count failure; Excel ESLint is already retained. Updated the prerequisite test to require MATLAB linters and recognize only the remaining optional compilation steps.
