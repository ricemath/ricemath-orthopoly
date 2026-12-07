/* Check of docs/excel-xll.md against the XLL. Included by harness.c after its support code.
 * The document must name every registered Excel id, and the text block after the example
 * marker must equal the lines that the exported UDFs give. */
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
static char doc_text[1 << 18];
/* Format one UDF result: a number with 12 significant digits or an Excel error name. */
static void doc_value(char *out, size_t size, const XLOPER12 *op) {
    if (op != NULL && op->xltype == xltypeNum) { (void)snprintf(out, size, "%.12g", op->val.num); }
    else if (op != NULL && op->xltype == xltypeErr && op->val.err == xlerrNum) { (void)snprintf(out, size, "#NUM!"); }
    else if (op != NULL && op->xltype == xltypeErr && op->val.err == xlerrValue) { (void)snprintf(out, size, "#VALUE!"); }
    else { (void)snprintf(out, size, "(unexpected result)"); }
}
/* One example line: "=ORTHOPOLY.<ID>(<args>) -> <value>". */
static void doc_line(char *out, size_t size, HMODULE dll, const char *proc, const char *sig, const char *call, const double *d) {
    char value[64];
    FARPROC symbol = GetProcAddress(dll, proc);
    const XLOPER12 *result = symbol == NULL ? NULL : call_udf(symbol, sig, d, none_q);
    doc_value(value, sizeof value, result);
    (void)snprintf(out, size, "=ORTHOPOLY.%s -> %s", call, value);
}
/* Read the whole document; 0 on failure. */
static size_t doc_read(const char *path) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) { return 0; }
    size_t len = fread(doc_text, 1, sizeof doc_text - 1, file);
    (void)fclose(file);
    doc_text[len] = 0;
    return len;
}
/* Count the registered Excel ids that the document does not name as `ORTHOPOLY.<ID>`. */
static unsigned doc_names(void) {
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char quoted[128]; (void)snprintf(quoted, sizeof quoted, "`%s`", rows[i].name);
        if (strstr(doc_text, quoted) == NULL) { (void)fprintf(stderr, "docs: the document does not name %s\n", rows[i].name); ++missing; }
    }
    return missing;
}
/* Compare the example lines with the text block after the marker; print the first difference. */
static unsigned doc_example(char lines[][160], size_t count) {
    const char *at = strstr(doc_text, DOC_MARKER);
    if (at == NULL) { (void)fprintf(stderr, "docs: no line %s\n", DOC_MARKER); return 1; }
    at = strstr(at, "```text\n");
    if (at == NULL) { (void)fprintf(stderr, "docs: no text block after the marker\n"); return 1; }
    at += strlen("```text\n");
    for (size_t i = 0; i <= count; ++i) {
        const char *end = strchr(at, '\n');
        size_t len = end == NULL ? strlen(at) : (size_t)(end - at);
        if (len > 0 && at[len - 1] == '\r') { --len; }
        const char *want_line = i < count ? lines[i] : "```";
        if (len != strlen(want_line) || strncmp(at, want_line, len) != 0) {
            (void)fprintf(stderr, "docs: example line %u differs\n  XLL:      %s\n  document: %.*s\n", (unsigned)(i + 1), want_line, (int)len, at);
            return 1;
        }
        if (end == NULL) { break; }
        at = end + 1;
    }
    return 0;
}
unsigned run_docs(HMODULE dll, const char *path) {
    static const double legendre[5] = {5, 0.3};
    static const double hermite[5] = {4, 0.7};
    static const double jacobi[5] = {3, 0.5, 0.25, 0.3};
    static const double bad[5] = {-1, 0.3};
    char lines[4][160];
    doc_line(lines[0], sizeof lines[0], dll, "xll_legendre_p", "BB", "LEGENDRE_P(5, 0.3)", legendre);
    doc_line(lines[1], sizeof lines[1], dll, "xll_hermite_h", "BB", "HERMITE_H(4, 0.7)", hermite);
    doc_line(lines[2], sizeof lines[2], dll, "xll_jacobi_p", "BBBB", "JACOBI_P(3, 0.5, 0.25, 0.3)", jacobi);
    doc_line(lines[3], sizeof lines[3], dll, "xll_legendre_p", "BB", "LEGENDRE_P(-1, 0.3)", bad);
    for (size_t i = 0; i < 4; ++i) { (void)printf("%s\n", lines[i]); }
    if (doc_read(path) == 0) { (void)fprintf(stderr, "docs: cannot read %s\n", path); return 1; }
    return doc_names() + doc_example(lines, 4);
}
