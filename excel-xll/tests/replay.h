#ifndef RICEMATH_XLL_TEST_REPLAY_H
#define RICEMATH_XLL_TEST_REPLAY_H

/* Replay of the fixture results file through the UDFs of the XLL. The harness
 * includes this file after its helpers (check, find_fn, same_bits), so both form one
 * unit. Line format: see the top of wasm/examples/fixture_results.rs.
 *   R, type, function number, name:line, arguments, results, status, detail
 * Numbers are 16 hex digits (f64 bits); `iN` is an integer; `nN` starts a slice of N
 * numbers; `-` is none. The last line is END and the count of R lines. */

#define REPLAY_ITEMS 4096U
#define REPLAY_FIELDS 8U
#define REPLAY_SHOWN 10U
#define REPLAY_EXACT 9007199254740992.0

typedef struct {
  double scalars[8];
  size_t scalar_count;
  double slice[REPLAY_ITEMS];
  size_t slice_count;
  size_t slice_wanted;
  int too_big;
  int bad;
} ReplayArgs;

typedef struct {
  double values[REPLAY_ITEMS];
  size_t count;
  int bad;
} ReplayResults;

typedef struct {
  size_t lines;
  size_t same;
  size_t differ;
  size_t unregistered;
  size_t too_big;
  size_t shown;
} ReplayCounts;

typedef XLOPER12 *(*ReplayFht)(XLOPER12 *, double, double, double, double, double, double);

/* The next item of a text up to the separator; NULL at the end. Like strtok, but with its own state. */
static char *replay_next(char **cursor, char separator) {
  char *start = *cursor;
  if (start == NULL || *start == '\0') {
    return NULL;
  }
  char *end = strchr(start, separator);
  if (end == NULL) {
    *cursor = NULL;
  } else {
    *end = '\0';
    *cursor = end + 1;
  }
  return start;
}

static double replay_bits(const char *token) {
  char *end = NULL;
  const uint64_t raw = strtoull(token, &end, 16);
  double value = 0.0;
  if (strlen(token) != 16U || *end != '\0') {
    return 0.0;
  }
  memcpy(&value, &raw, sizeof value);
  return value;
}

static int replay_is_hex(const char *token) {
  return strlen(token) == 16U && strspn(token, "0123456789abcdef") == 16U;
}

static void replay_arg_item(ReplayArgs *args, const char *token) {
  if (token[0] == 'i') {
    const double value = (double)strtoull(token + 1, NULL, 10);
    if (value > REPLAY_EXACT || args->scalar_count >= 8U) {
      args->too_big = 1;
    } else {
      args->scalars[args->scalar_count++] = value;
    }
  } else if (token[0] == 'n') {
    args->slice_wanted = (size_t)strtoull(token + 1, NULL, 10);
    if (args->slice_wanted > REPLAY_ITEMS) {
      args->bad = 1;
    }
  } else if (replay_is_hex(token) && args->slice_count < args->slice_wanted) {
    args->slice[args->slice_count++] = replay_bits(token);
  } else if (replay_is_hex(token) && args->scalar_count < 8U) {
    args->scalars[args->scalar_count++] = replay_bits(token);
  } else if (strcmp(token, "-") != 0) {
    args->bad = 1;
  }
}

static void replay_parse_args(char *text, ReplayArgs *args) {
  memset(args, 0, sizeof *args);
  char *cursor = text;
  for (const char *token = replay_next(&cursor, ','); token != NULL; token = replay_next(&cursor, ',')) {
    replay_arg_item(args, token);
  }
}

static void replay_parse_results(char *text, ReplayResults *results) {
  memset(results, 0, sizeof *results);
  char *cursor = text;
  for (const char *token = replay_next(&cursor, ','); token != NULL; token = replay_next(&cursor, ',')) {
    if (strcmp(token, "-") == 0) {
      continue;
    }
    if (!replay_is_hex(token) || results->count >= REPLAY_ITEMS) {
      results->bad = 1;
      return;
    }
    results->values[results->count++] = replay_bits(token);
  }
}

typedef void (*ReplayAnyFn)(void);

static ReplayAnyFn replay_find(HMODULE xll, const char *name) {
  char symbol[NAME_CAP + 8];
  ReplayAnyFn slot = NULL;
  (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
  find_fn(xll, symbol, (void *)&slot);
  return slot;
}

/* The UDF result of the fixture function `name`, or NULL when no UDF replays it. */
static const XLOPER12 *replay_call_fht(HMODULE xll, const ReplayArgs *args) {
  static XLOPER12 cells[REPLAY_ITEMS];
  static XLOPER12 multi;
  ReplayFht fht = (ReplayFht)replay_find(xll, "fht");
  Fn1 scratch_len = (Fn1)replay_find(xll, "fht_scratch_len");
  if (fht == NULL || scratch_len == NULL || args->scalar_count != 4U || args->slice_count == 0U) {
    return NULL;
  }
  for (size_t i = 0U; i < args->slice_count; i++) {
    cells[i].xltype = xltypeNum;
    cells[i].val.num = args->slice[i];
  }
  multi.xltype = xltypeMulti;
  multi.val.array.lparray = cells;
  multi.val.array.rows = (int32_t)args->slice_count;
  multi.val.array.columns = 1;
  const XLOPER12 *needed = scratch_len((double)args->slice_count);
  if (needed->xltype != xltypeNum) {
    return needed;
  }
  const double *s = args->scalars;
  return fht(&multi, s[0], s[2], s[3], s[1], (double)args->slice_count, needed->val.num);
}

static const XLOPER12 *replay_call(HMODULE xll, const char *name, const ReplayArgs *args) {
  const double *s = args->scalars;
  if (strcmp(name, "ln_gamma") == 0 && args->scalar_count == 2U) {
    Fn2 fn = (Fn2)replay_find(xll, name);
    return fn == NULL ? NULL : fn(s[0], s[1]);
  }
  if (strcmp(name, "low_ringing_offset") == 0 && args->scalar_count == 4U) {
    Fn4 fn = (Fn4)replay_find(xll, name);
    return fn == NULL ? NULL : fn(s[0], s[1], s[2], s[3]);
  }
  if (strcmp(name, "coefficients") == 0 && args->scalar_count == 5U) {
    Fn5 fn = (Fn5)replay_find(xll, name);
    return fn == NULL ? NULL : fn(s[0], s[1], s[2], s[3], s[4]);
  }
  if (strcmp(name, "fht") == 0) {
    return replay_call_fht(xll, args);
  }
  return NULL;
}

/* The Excel error that a C status maps to: invalid input and overflow are #NUM!. */
static int32_t replay_error_for(long status) {
  return (status == RM_FFTLOG_INVALID || status == RM_FFTLOG_OVERFLOW) ? xlerrNum : xlerrValue;
}

static int replay_same(const XLOPER12 *r, long status, const ReplayResults *want) {
  if (status != 0L) {
    return is_err(r, replay_error_for(status));
  }
  if (r->xltype == xltypeNum) {
    return want->count == 1U && same_bits(r->val.num, want->values[0]);
  }
  if (r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != want->count) {
    return 0;
  }
  for (size_t i = 0U; i < want->count; i++) {
    if (!cell_is(r->val.array.lparray, i, want->values[i])) {
      return 0;
    }
  }
  return 1;
}

static void replay_note(ReplayCounts *counts, const char *case_name, const char *why) {
  counts->differ++;
  if (counts->shown < REPLAY_SHOWN) {
    counts->shown++;
    (void)printf("replay difference: %s: %s\n", case_name, why);
  }
}

/* One R line, already split into fields. */
static void replay_row(HMODULE xll, char *fields[REPLAY_FIELDS], ReplayCounts *counts) {
  static ReplayArgs args;
  static ReplayResults results;
  char function[NAME_CAP];
  const char *case_name = fields[3];
  const size_t length = strcspn(case_name, ":");
  const long status = strtol(fields[6], NULL, 10);
  (void)snprintf(function, sizeof function, "%.*s", (int)(length < NAME_CAP ? length : NAME_CAP - 1U), case_name);
  replay_parse_args(fields[4], &args);
  replay_parse_results(fields[5], &results);
  if (args.too_big) {
    counts->too_big++;
    return;
  }
  if (args.bad || results.bad) {
    replay_note(counts, case_name, "the line cannot be read");
    return;
  }
  const XLOPER12 *r = replay_call(xll, function, &args);
  if (r == NULL) {
    counts->unregistered++;
  } else if (replay_same(r, status, &results)) {
    counts->lines++;
    counts->same++;
  } else {
    counts->lines++;
    replay_note(counts, case_name, "bits or error differ from the Rust core");
  }
}

/* Splits one line at tabs. Returns the number of fields. */
static size_t replay_split(char *line, char *fields[REPLAY_FIELDS]) {
  size_t count = 0U;
  for (char *at = line; at != NULL && count < REPLAY_FIELDS;) {
    fields[count++] = at;
    at = strchr(at, '\t');
    if (at != NULL) {
      *at++ = '\0';
    }
  }
  return count;
}

static char *replay_read(const char *path) {
  FILE *file = fopen(path, "rb");
  char *text = NULL;
  if (file == NULL) {
    return NULL;
  }
  text = malloc(1U << 24);
  if (text != NULL) {
    const size_t size = fread(text, 1U, (1U << 24) - 1U, file);
    text[size] = '\0';
  }
  (void)fclose(file);
  return text;
}

/* Replays every R line of the results file. A missing file fails. */
static void replay_run(HMODULE xll, const char *path) {
  ReplayCounts counts;
  size_t declared = 0U;
  size_t rows = 0U;
  char *text = replay_read(path);
  memset(&counts, 0, sizeof counts);
  check(text != NULL, "the fixture results file is read");
  if (text == NULL) {
    return;
  }
  char *cursor = text;
  for (char *line = replay_next(&cursor, '\n'); line != NULL; line = replay_next(&cursor, '\n')) {
    char *fields[REPLAY_FIELDS] = {NULL};
    const size_t count = replay_split(line, fields);
    if (count == REPLAY_FIELDS && strcmp(fields[0], "R") == 0) {
      rows++;
      replay_row(xll, fields, &counts);
    } else if (count == 2U && strcmp(fields[0], "END") == 0) {
      declared = (size_t)strtoull(fields[1], NULL, 10);
    }
  }
  (void)printf("replay: %lu R lines, %lu replayed, %lu same, %lu differ, %lu not registered, %lu above 2^53\n",
               (unsigned long)rows, (unsigned long)counts.lines, (unsigned long)counts.same,
               (unsigned long)counts.differ, (unsigned long)counts.unregistered,
               (unsigned long)counts.too_big);
  check(counts.differ == 0U, "every replayed R line gives the same bits or the mapped error");
  check(declared == 0U || declared == rows, "the END count equals the R lines");
  free(text);
}

#endif
