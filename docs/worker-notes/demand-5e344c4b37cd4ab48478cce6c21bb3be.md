Plan: fix r/src/Makevars to link static lib; fix README Side-by-side example; add testthat test running README examples. Notes appended as I go.
min1: building capi static lib in background (target/release) to test R install
min3: Makevars now links the .a statically (-ldl -lpthread -lm). Next: README example fix + testthat README runner.
