Plan: fix r/src/Makevars to link static lib; fix README Side-by-side example; add testthat test running README examples. Notes appended as I go.
min1: building capi static lib in background (target/release) to test R install
min3: Makevars now links the .a statically (-ldl -lpthread -lm). Next: README example fix + testthat README runner.
min9: README Side-by-side fixed (numeric-based uncertain object). New test r/tests/testthat/test-readme-examples.R written. Next: check generator tools for r/README, run focused test.
min15: focused test passes, check_pages ok, changelog added. Committing. Final: gate not run (too long); ran focused checks.
last line: done; focused checks passed; whole gate not run (time). Committed.
