#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export ADA_BUILD_ROOT="${ADA_BUILD_ROOT:-$PWD/target/ada}"
nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
exec nice -n 10 "$ADA_BUILD_ROOT/bin/run_tests"
