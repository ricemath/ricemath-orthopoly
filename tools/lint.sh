#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds no library.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH PERL5LIB LC_ALL=C.UTF-8
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

need() { # need TOOL...: a missing tool is an error
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "lint: required tool $tool is not installed" >&2; return 1; }
    done
}

lint_capi() {
    need gcc g++ clang-tidy cppcheck || return 1
    c_files=$(files capi '*.c')
    for c in $c_files; do
        gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -I capi/include -c "$c" -o /dev/null || return 1
    done
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | gcc -std=c11 -Wall -Wextra -Wpedantic -Werror -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 -Wall -Wextra -Wpedantic -Werror -fsyntax-only -I . -x c++ - || return 1
    done
    # shellcheck disable=SC2086
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $c_files -- -std=c99 -I capi/include || return 1
    # shellcheck disable=SC2086
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -I capi/include $c_files
}

lint_wasm() {
    need node tsc || return 1
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -n "$(files wasm 'js/*.js')" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
    need gofumpt goimports staticcheck golangci-lint go || return 1
    export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
    export XDG_CACHE_HOME="$OUT/cache" GOCACHE="$OUT/cache/go-build" GOLANGCI_LINT_CACHE="$OUT/cache/golangci-lint"
    mkdir -p "$GOCACHE" "$GOLANGCI_LINT_CACHE"
    for tool in gofumpt goimports; do
        found=$("$tool" -l go)
        if [ -n "$found" ]; then printf '%s\n' "$found"; return 1; fi
    done
    (cd go && go vet -tags ricemath_capi ./... && staticcheck -tags ricemath_capi ./... && golangci-lint run --build-tags ricemath_capi ./...)
}

lint_ada() {
    need gnatcheck || return 1
    export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
    nice -n 10 gnatcheck -P ada/ricemath_orthopoly.gpr -U -j2 -rules -from=gnatcheck.rules || return 1
    nice -n 10 gnatcheck -P ada/tests/tests.gpr -U -j2 -rules -from=../gnatcheck.rules
}

lint_r() {
    need Rscript || return 1
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    need javac || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    need dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format csharp/tests/RiceMath.Orthopoly.Tests.csproj --verify-no-changes --no-restore
}

lint_fortran() { # a file waits until the modules that it uses exist
    need gfortran || return 1
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/log" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/log" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    need cobc || return 1
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM -I cobol/copy "$f" || return 1
    done
}

lint_perl() {
    need perlcritic podchecker || return 1
    perl_files=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
    # shellcheck disable=SC2086
    perlcritic --profile perl/.perlcriticrc $perl_files || return 1
    for f in $(files perl '*.pm'); do
        pod=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$pod"; return 1; }
        case $pod in *WARNING*) echo "$pod"; return 1 ;; esac
    done
}

lint_matlab() {
    need mh_style mh_lint mh_metric || return 1
    if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);'; then
        echo "MATLAB lint exceptions need a reason"; return 1
    fi
    for tool in mh_style mh_lint mh_metric; do
        if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/ || return 1
        else "$tool" --brief matlab/ || return 1; fi
    done
}

lint_excel() {
    need tsc eslint node || return 1
    [ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "lint: package typescript-eslint is missing under $JS_TOOLS" >&2; return 1; }
    [ -d "$JS_TOOLS/node_modules/@types/node" ] || { echo "lint: package @types/node is missing under $JS_TOOLS" >&2; return 1; }
    tsc -p excel/tsconfig.json --noEmit || return 1
    # shellcheck disable=SC2046
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" $(files excel 'tests/*.test.ts') || return 1
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (lint_"$language") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
