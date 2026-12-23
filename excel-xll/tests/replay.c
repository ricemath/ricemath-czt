/* Replay of the fixture results file through the UDFs of the XLL. This file is part of the harness: harness.c
 * includes it after its helper functions (check, bits, is_error, load_proc).
 *
 * The results file has one R line for each fixture row and an END line (see docs/c-api.md):
 *   R <type> <function number> <name:case> <arguments> <results> <status> <detail>
 * A floating-point number is 16 hexadecimal digits of its bits, an integer is `i` and decimal digits, a slice
 * argument is `n` and its length followed by its numbers. A `-` field is none, not a number. */

#define REPLAY_LINE 262144U
#define REPLAY_ITEMS 16384U
#define REPLAY_FIELDS 8U
#define REPLAY_SHOWN 10U
/* The sine and cosine of the C runtime that runs the XLL are not the ones of the machine that wrote the results
 * file, so the last bits of a transform can differ. Such a cell is accepted at this relative size of the largest
 * wanted cell, and it is counted as near; the first difference above it is a failure. */
#define REPLAY_NEAR 1e-12
#define REPLAY_MAX_COUNT 9007199254740992.0 /* integer arguments above 2^53 are not replayed */

typedef enum replay_kind { KIND_CZT, KIND_SPIRAL, KIND_BAND, KIND_ZOOM, KIND_NONE } replay_kind;

typedef struct replay_counts {
    unsigned lines;
    unsigned replayed;
    unsigned near_bits;
    unsigned unregistered;
    unsigned too_large;
    unsigned differences;
} replay_counts;

/* The numbers of one list field: scalars before the slice, the numbers of the slice after its `n` token. */
typedef struct replay_list {
    double scalars[16];
    size_t scalar_count;
    double slice[REPLAY_ITEMS];
    size_t slice_count;
    int too_large;
    int ok;
} replay_list;

static char g_line[REPLAY_LINE];
static replay_list g_args;
static replay_list g_want;
static XLOPER12 g_replay_cells[3][REPLAY_ITEMS];
static XLOPER12 g_replay_arrays[3];

static int parse_bits(const char *token, double *out)
{
    char *end = NULL;
    uint64_t value;
    size_t i;

    for (i = 0; i < 16U; i++) {
        if (token[i] == '\0' || strchr("0123456789abcdef", token[i]) == NULL) {
            return 0;
        }
    }
    if (token[16] != '\0' && token[16] != ',') {
        return 0;
    }
    value = (uint64_t)strtoull(token, &end, 16);
    if (end != token + 16) {
        return 0;
    }
    memcpy(out, &value, sizeof *out);
    return 1;
}

/* One token: bits, `i` and an integer, or `n` and a length. */
static void parse_token(const char *token, int *in_slice, replay_list *list)
{
    double value = 0.0;
    double *slot;
    size_t *count;

    if (token[0] == 'n') {
        *in_slice = 1;
        return;
    }
    if (token[0] == 'i') {
        value = strtod(token + 1, NULL);
        list->too_large = list->too_large || value > REPLAY_MAX_COUNT || value < -REPLAY_MAX_COUNT;
    } else if (!parse_bits(token, &value)) {
        list->ok = 0;
        return;
    }
    count = *in_slice ? &list->slice_count : &list->scalar_count;
    if (*count >= (*in_slice ? REPLAY_ITEMS : 16U)) {
        list->ok = 0;
        return;
    }
    slot = *in_slice ? &list->slice[*count] : &list->scalars[*count];
    *slot = value;
    (*count)++;
}

/* Parse a comma list; a field `-` is none. The text of the field is changed. */
static void parse_list(char *field, replay_list *list)
{
    int in_slice = 0;
    char *token = field;

    memset(list, 0, offsetof(replay_list, slice));
    list->slice_count = 0;
    list->too_large = 0;
    list->ok = 1;
    if (strcmp(field, "-") == 0) {
        return;
    }
    while (token != NULL && list->ok) {
        char *comma = strchr(token, ',');
        if (comma != NULL) {
            *comma = '\0';
        }
        parse_token(token, &in_slice, list);
        token = comma != NULL ? comma + 1 : NULL;
    }
}

static void make_array(size_t slot, const double *values, size_t count, size_t columns)
{
    size_t i;
    memset(g_replay_cells[slot], 0, count * sizeof(XLOPER12));
    for (i = 0; i < count; i++) {
        g_replay_cells[slot][i].val.num = values[i];
        g_replay_cells[slot][i].xltype = xltypeNum;
    }
    memset(&g_replay_arrays[slot], 0, sizeof g_replay_arrays[slot]);
    g_replay_arrays[slot].val.array.lparray = g_replay_cells[slot];
    g_replay_arrays[slot].val.array.rows = (int32_t)(count / columns);
    g_replay_arrays[slot].val.array.columns = (int32_t)columns;
    g_replay_arrays[slot].xltype = xltypeMulti;
}

static replay_kind kind_of(const char *name)
{
    if (strcmp(name, "czt") == 0) {
        return KIND_CZT;
    }
    if (strcmp(name, "czt_spiral") == 0) {
        return KIND_SPIRAL;
    }
    if (strcmp(name, "band_frequencies") == 0) {
        return KIND_BAND;
    }
    return strcmp(name, "zoom_fft") == 0 ? KIND_ZOOM : KIND_NONE;
}

typedef XLOPER12 *(*udf_spiral)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(*udf_band)(double, double, double, double);
typedef XLOPER12 *(*udf_zoom)(XLOPER12 *, double, double, double, double, double);

/* Call the UDF of a row through its exported address. */
static XLOPER12 *call_row(FARPROC address, replay_kind kind, const replay_list *args)
{
    const double *s = args->scalars;
    udf_direct direct = NULL;
    udf_spiral spiral = NULL;
    udf_band band = NULL;
    udf_zoom zoom = NULL;

    switch (kind) {
    case KIND_CZT:
        make_array(0, args->slice, args->slice_count, 2U);
        load_proc((void *)&direct, address);
        return args->scalar_count == 3U ? direct(&g_replay_arrays[0], s[0], s[1], s[2]) : NULL;
    case KIND_SPIRAL:
        make_array(0, args->slice, args->slice_count, 2U);
        make_array(1, s, 2U, 2U);
        make_array(2, s + 2, 2U, 2U);
        load_proc((void *)&spiral, address);
        return args->scalar_count == 5U ? spiral(&g_replay_arrays[0], &g_replay_arrays[1], &g_replay_arrays[2], s[4])
                                        : NULL;
    case KIND_BAND:
        load_proc((void *)&band, address);
        return args->scalar_count == 4U ? band(s[0], s[1], s[2], s[3]) : NULL;
    case KIND_ZOOM:
        make_array(0, args->slice, args->slice_count, 1U);
        load_proc((void *)&zoom, address);
        return args->scalar_count == 5U ? zoom(&g_replay_arrays[0], s[0], s[1], s[2], s[3], s[4]) : NULL;
    default:
        return NULL;
    }
}

/* 2: the result holds exactly the wanted numbers, as a number or as cells row by row; 1: all cells are near;
 * 0: not equal. */
static int result_matches(const XLOPER12 *result, const replay_list *want)
{
    size_t i;
    size_t cells;
    double scale = 1.0;
    int exact = 1;

    if (result == NULL) {
        return 0;
    }
    if ((result->xltype & xltypeMask) == xltypeNum) {
        return want->scalar_count == 1U && bits(result->val.num) == bits(want->scalars[0]) ? 2 : 0;
    }
    if ((result->xltype & xltypeMask) != xltypeMulti) {
        return 0;
    }
    cells = (size_t)result->val.array.rows * (size_t)result->val.array.columns;
    if (cells != want->scalar_count) {
        return 0;
    }
    for (i = 0; i < cells; i++) {
        scale = fabs(want->scalars[i]) > scale ? fabs(want->scalars[i]) : scale;
    }
    for (i = 0; i < cells; i++) {
        const double got = result->val.array.lparray[i].val.num;
        exact = exact && bits(got) == bits(want->scalars[i]);
        if (!(fabs(got - want->scalars[i]) <= REPLAY_NEAR * scale) && bits(got) != bits(want->scalars[i])) {
            return 0;
        }
    }
    return exact ? 2 : 1;
}

/* Split a line at tabs; returns the number of fields. */
static size_t split_fields(char *line, char *fields[REPLAY_FIELDS])
{
    size_t count = 0;
    char *cursor = line;

    while (cursor != NULL && count < REPLAY_FIELDS) {
        char *tab = strchr(cursor, '\t');
        fields[count++] = cursor;
        if (tab != NULL) {
            *tab = '\0';
        }
        cursor = tab != NULL ? tab + 1 : NULL;
    }
    return count;
}

static void report_difference(replay_counts *counts, const char *name)
{
    counts->differences++;
    if (counts->differences <= REPLAY_SHOWN) {
        (void)printf("replay difference: %s\n", name);
    }
}

/* Replay one R line. */
static void replay_line(HMODULE xll, char *line, replay_counts *counts)
{
    char *fields[REPLAY_FIELDS];
    char name[64];
    char proc[80];
    char *colon;
    FARPROC address;
    replay_kind kind;
    const XLOPER12 *result;
    long status;
    int match;

    if (split_fields(line, fields) != REPLAY_FIELDS) {
        report_difference(counts, "R line without 8 fields");
        return;
    }
    (void)snprintf(name, sizeof name, "%s", fields[3]);
    colon = strchr(name, ':');
    if (colon != NULL) {
        *colon = '\0';
    }
    (void)snprintf(proc, sizeof proc, "xll_%s", name);
    address = GetProcAddress(xll, proc);
    kind = kind_of(name);
    if (address == NULL || kind == KIND_NONE) {
        counts->unregistered++;
        return;
    }
    parse_list(fields[4], &g_args);
    parse_list(fields[5], &g_want);
    if (g_args.too_large) {
        counts->too_large++;
        return;
    }
    status = strtol(fields[6], NULL, 10);
    result = g_args.ok && g_want.ok ? call_row(address, kind, &g_args) : NULL;
    counts->replayed++;
    if (status != 0) {
        if (!is_error(result, status == RM_CZT_STATUS_INVALID_INPUT ? xlerrNum : xlerrValue)) {
            report_difference(counts, fields[3]);
        }
        return;
    }
    match = result_matches(result, &g_want);
    counts->near_bits += match == 1 ? 1U : 0U;
    if (match == 0) {
        report_difference(counts, fields[3]);
    }
}

/* Replay the results file. A missing file or END line, or any difference, is a failure. */
static void run_replay(HMODULE xll, const char *path)
{
    replay_counts counts = {0, 0, 0, 0, 0, 0};
    FILE *file = fopen(path, "r");
    long end_count = -1;

    check(file != NULL, "the results file can be read");
    if (file == NULL) {
        return;
    }
    while (fgets(g_line, (int)sizeof g_line, file) != NULL) {
        g_line[strcspn(g_line, "\r\n")] = '\0';
        if (strncmp(g_line, "R\t", 2) == 0) {
            counts.lines++;
            replay_line(xll, g_line, &counts);
        } else if (strncmp(g_line, "END\t", 4) == 0) {
            end_count = strtol(g_line + 4, NULL, 10);
        } else if (strncmp(g_line, "END ", 4) == 0) {
            end_count = strtol(g_line + 4, NULL, 10);
        }
    }
    (void)fclose(file);
    check(end_count >= 0 && (unsigned long)end_count == counts.lines, "the END line counts the R lines");
    check(counts.differences == 0U, "every replayed line has the same bits or the mapped error");
    check(counts.replayed > 0U, "at least one R line is replayed");
    (void)printf("replay: %u R lines, %u replayed (%u with last-bit differences), %u not registered yet, %u above 2^53 skipped, "
                 "%u differences\n",
                 counts.lines, counts.replayed, counts.near_bits, counts.unregistered, counts.too_large, counts.differences);
}
