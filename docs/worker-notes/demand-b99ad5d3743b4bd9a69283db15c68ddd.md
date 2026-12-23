Plan: fix clippy expect() in helper fns of capi/tests/propagate.rs (static_lib, out_dir, run) by returning Option/Result; expect only in #[test] fns.
Then run clippy and the propagate test, commit.
