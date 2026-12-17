# ORTHOPOLY-R-PACKAGE-IN-R-DIRECTORY

Add an R package under r/ that calls the C library in capi/ through .Call, with testthat tests that replay the repository fixtures, a user page r/README.md, and a tools/gate.sh step for Rscript.

Why: the owner asked for R support laid out like python/ and go/, written only from the header and this repository, with the user page wired into tools/check_pages.py.

Next: read the C header, an existing binding, gate.sh, and the page checker, then write the package.
