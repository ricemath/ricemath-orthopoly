I will reproduce the Excel package gate failure and inspect the task's allowed files.
I will preserve the authorized branch and existing deletions, and avoid fixture changes.
I will add a focused regression check where needed, fix the cause, and run the declared gate.
The full gate stops at a missing aarch64 Rust target; I am reproducing the Excel checks separately. The existing optional-tool test appears to conflict with the gate's current required-tool policy.
