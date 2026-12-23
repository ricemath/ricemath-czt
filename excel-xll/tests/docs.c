/* Document check of the XLL harness (included by harness.c): calls three UDFs of different modules and one error
 * case, prints the example lines, and compares them with the text block after the marker in docs/excel-xll.md. */
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_FENCE "```text\n"
#define DOC_FILE_MAX 65536U
#define DOC_LINE_MAX 512U
#define DOC_LINES 16U

static char g_doc_text[DOC_FILE_MAX];
static char g_example[DOC_LINES][DOC_LINE_MAX];

static void doc_append(char *line, const char *text)
{
    size_t used = strlen(line);
    (void)snprintf(line + used, DOC_LINE_MAX - used, "%s", text);
}

static void doc_cell(char *line, const XLOPER12 *cell)
{
    char text[64];
    if ((cell->xltype & xltypeMask) == xltypeNum) {
        (void)snprintf(text, sizeof text, "%.12g", cell->val.num);
    } else {
        (void)snprintf(text, sizeof text, "?");
    }
    doc_append(line, text);
}

/* Append the cells of `result` as "(a, b); (c, d)", or "#NUM!" for the error. */
static void doc_result(char *line, const XLOPER12 *result)
{
    size_t row;
    size_t col;
    if (result == NULL) {
        doc_append(line, "no result");
        return;
    }
    if ((result->xltype & xltypeMask) == xltypeErr) {
        doc_append(line, result->val.err == xlerrNum ? "#NUM!" : "other error");
        return;
    }
    if ((result->xltype & xltypeMask) != xltypeMulti) {
        doc_cell(line, result);
        return;
    }
    for (row = 0; row < (size_t)result->val.array.rows; row++) {
        doc_append(line, row == 0U ? "(" : "; (");
        for (col = 0; col < (size_t)result->val.array.columns; col++) {
            if (col > 0U) {
                doc_append(line, ", ");
            }
            doc_cell(line, &result->val.array.lparray[row * (size_t)result->val.array.columns + col]);
        }
        doc_append(line, ")");
    }
}

static void doc_make_example(HMODULE xll)
{
    const double samples[8] = {1.0, 0.0, 2.0, 0.0, 3.0, 0.0, 4.0, 0.0};
    const double value_cells[2] = {3.0, 4.0};
    const double variance_cells[3] = {0.1, 0.2, 0.05};
    udf_band band = NULL;
    udf_direct fast = NULL;
    udf_two amp = NULL;
    FARPROC p_band = need_proc(xll, "xll_band_frequencies");
    FARPROC p_fast = need_proc(xll, "xll_czt");
    FARPROC p_amp = need_proc(xll, "xll_amplitude_phase_u");

    memset(g_example, 0, sizeof g_example);
    if (p_band == NULL || p_fast == NULL || p_amp == NULL) {
        return;
    }
    load_proc((void *)&band, p_band);
    load_proc((void *)&fast, p_fast);
    load_proc((void *)&amp, p_amp);
    make_array(0, samples, 8U, 2U);
    make_array(1, value_cells, 2U, 2U);
    make_array(2, variance_cells, 3U, 3U);

    doc_append(g_example[0], "CZT.BAND_FREQUENCIES(0.5, 1.5, 3, 1) = ");
    doc_result(g_example[0], band(0.5, 1.5, 3.0, 1.0));
    doc_append(g_example[1], "CZT.CZT(x, 0.1, 0.05, 2) = ");
    doc_result(g_example[1], fast(&g_replay_arrays[0], 0.1, 0.05, 2.0));
    doc_append(g_example[2], "CZT.AMPLITUDE_PHASE_U(value, variance) = ");
    doc_result(g_example[2], amp(&g_replay_arrays[1], &g_replay_arrays[2]));
    doc_append(g_example[3], "CZT.CZT(x, 0.1, 2, 2) = ");
    doc_result(g_example[3], fast(&g_replay_arrays[0], 0.1, 2.0, 2.0));
}

/* Read the document; return the size of the text or 0. */
static size_t doc_read(const char *path)
{
    FILE *file = fopen(path, "rb");
    size_t size;
    if (file == NULL) {
        return 0;
    }
    size = fread(g_doc_text, 1U, DOC_FILE_MAX - 1U, file);
    (void)fclose(file);
    g_doc_text[size] = '\0';
    return size;
}

/* Compare the example lines with the lines of the text block that follows the marker. */
static void doc_compare_example(const char *text)
{
    const char *at = strstr(text, DOC_MARKER);
    size_t line = 0;
    if (at == NULL) {
        (void)printf("FAIL: the document has no line %s\n", DOC_MARKER);
        g_failures++;
        return;
    }
    at = strstr(at, DOC_FENCE);
    if (at == NULL) {
        (void)puts("FAIL: the marker is not followed by a text block");
        g_failures++;
        return;
    }
    at += strlen(DOC_FENCE);
    while (line < DOC_LINES && g_example[line][0] != '\0') {
        size_t length = strlen(g_example[line]);
        if (strncmp(at, g_example[line], length) != 0 || at[length] != '\n') {
            (void)printf("FAIL: example line %u differs. Harness: %s\n", (unsigned)(line + 1U), g_example[line]);
            g_failures++;
            return;
        }
        at += length + 1U;
        line++;
    }
    check(strncmp(at, "```", 3U) == 0, "the text block of the document has no more lines than the harness example");
}

static void doc_check_ids(const char *text)
{
    size_t i;
    for (i = 0; i < g_register_count; i++) {
        char id[80];
        (void)snprintf(id, sizeof id, "`%s`", g_registered[i].name);
        if (strstr(text, id) == NULL) {
            (void)printf("FAIL: the document does not name %s\n", g_registered[i].name);
            g_failures++;
        }
    }
}

static void run_docs_check(HMODULE xll, const char *path)
{
    size_t i;
    if (doc_read(path) == 0U) {
        (void)printf("FAIL: cannot read the document %s\n", path);
        g_failures++;
        return;
    }
    doc_make_example(xll);
    for (i = 0; i < DOC_LINES && g_example[i][0] != '\0'; i++) {
        (void)printf("example: %s\n", g_example[i]);
    }
    doc_compare_example(g_doc_text);
    doc_check_ids(g_doc_text);
}
