I will inspect the existing C number forms and their generated coverage before changing code.
I will preserve the existing API and fixtures and fix only task-related gaps.
I will run focused C tests, generator checks and required lint checks; the factory runs the full gate.
The C API already exposes native f32 calls but has no ratio or integer forms. I am checking the shared list and generator interfaces before adding generated exports.
Generated scalar ratio and integer exports now use checked conversions; list and structured exceptions are generated on the C page. Next: generator execution, boundary tests and dependent-language checks.
