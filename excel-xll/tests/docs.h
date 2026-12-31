#ifndef RICEMATH_XLL_TEST_DOCS_H
#define RICEMATH_XLL_TEST_DOCS_H

/* Document check of the XLL harness. It is one unit with harness.c (included there).
 * It prints the example lines through the exported UDFs and compares them with the
 * text block that follows the marker line in docs/excel-xll.md. It also checks that
 * the document names every registered Excel id. The path is relative to the working
 * folder of the gate. */

#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINE_CAP 256U
#define DOC_MAX_LINES 16U
#define DOC_FILE_CAP 262144U

/* Text of one UDF result: numbers with 12 significant digits, one error as #NUM! or #VALUE!. */
static void format_result(const XLOPER12 *r, char *out, size_t cap) {
  if (r == NULL) {
    (void)snprintf(out, cap, "no result");
  } else if (r->xltype == xltypeNum) {
    (void)snprintf(out, cap, "%.12g", r->val.num);
  } else if (r->xltype == xltypeErr && r->val.err == xlerrNum) {
    (void)snprintf(out, cap, "#NUM!");
  } else if (r->xltype == xltypeErr && r->val.err == xlerrValue) {
    (void)snprintf(out, cap, "#VALUE!");
  } else if (r->xltype == xltypeMulti && r->val.array.columns == 2 && r->val.array.rows == 1 &&
             r->val.array.lparray[0].xltype == xltypeNum && r->val.array.lparray[1].xltype == xltypeNum) {
    (void)snprintf(out, cap, "%.12g %.12g", r->val.array.lparray[0].val.num,
                   r->val.array.lparray[1].val.num);
  } else {
    (void)snprintf(out, cap, "unexpected result type %u", (unsigned)r->xltype);
  }
}

/* Fills the lines of the example. Returns the number of lines. */
static size_t example_lines(HMODULE xll, char lines[][DOC_LINE_CAP]) {
  Fn2 gamma = NULL;
  Fn4 offset = NULL;
  Fn2 center = NULL;
  char text[96];
  find_fn(xll, "xll_ln_gamma", (void *)&gamma);
  find_fn(xll, "xll_low_ringing_offset", (void *)&offset);
  find_fn(xll, "xll_reciprocal_center", (void *)&center);
  if (gamma == NULL || offset == NULL || center == NULL) {
    return 0U;
  }
  format_result(gamma(0.25, 0.5), text, sizeof text);
  (void)snprintf(lines[0], DOC_LINE_CAP, "=FFTLOG.LN_GAMMA(0.25, 0.5)  ->  %s", text);
  format_result(offset(0.5, 0.0, 0.1, 0.0), text, sizeof text);
  (void)snprintf(lines[1], DOC_LINE_CAP, "=FFTLOG.LOW_RINGING_OFFSET(0.5, 0, 0.1, 0)  ->  %s", text);
  format_result(center(2.0, 0.25), text, sizeof text);
  (void)snprintf(lines[2], DOC_LINE_CAP, "=FFTLOG.RECIPROCAL_CENTER(2, 0.25)  ->  %s", text);
  format_result(gamma(0.0, 0.0), text, sizeof text);
  (void)snprintf(lines[3], DOC_LINE_CAP, "=FFTLOG.LN_GAMMA(0, 0)  ->  %s", text);
  return 4U;
}

static char *read_document(void) {
  FILE *file = fopen(DOC_PATH, "rb");
  char *text = NULL;
  if (file == NULL) {
    return NULL;
  }
  text = malloc(DOC_FILE_CAP);
  if (text != NULL) {
    size_t used = fread(text, 1U, DOC_FILE_CAP - 1U, file);
    text[used] = '\0';
  }
  (void)fclose(file);
  return text;
}

/* Copies the lines of the text block after the marker (between the fences). */
static size_t doc_block(const char *doc, char lines[][DOC_LINE_CAP]) {
  const char *p = strstr(doc, DOC_MARKER);
  size_t count = 0U;
  if (p == NULL) {
    return 0U;
  }
  p = strstr(p, "```text\n");
  if (p == NULL) {
    return 0U;
  }
  p += strlen("```text\n");
  while (*p != '\0' && strncmp(p, "```", 3U) != 0 && count < DOC_MAX_LINES) {
    size_t len = strcspn(p, "\n");
    size_t keep = len < DOC_LINE_CAP - 1U ? len : DOC_LINE_CAP - 1U;
    if (keep > 0U && p[keep - 1U] == '\r') {
      keep--;
    }
    memcpy(lines[count], p, keep);
    lines[count][keep] = '\0';
    count++;
    p += len;
    if (*p == '\n') {
      p++;
    }
  }
  return count;
}

static void check_doc_names(const char *doc) {
  for (size_t i = 0U; i < g_reg_count; i++) {
    if (strstr(doc, g_reg[i].name) == NULL) {
      (void)fprintf(stderr, "FAIL: %s does not name %s\n", DOC_PATH, g_reg[i].name);
    }
    check(strstr(doc, g_reg[i].name) != NULL, "the document names every registered Excel id");
  }
}

static void check_docs(HMODULE xll) {
  static char have[DOC_MAX_LINES][DOC_LINE_CAP];
  static char want[DOC_MAX_LINES][DOC_LINE_CAP];
  char *doc = read_document();
  size_t have_count = 0U;
  size_t want_count = 0U;
  if (doc == NULL) {
    (void)fprintf(stderr, "FAIL: cannot read %s\n", DOC_PATH);
    check(0, "the document exists");
    return;
  }
  check_doc_names(doc);
  have_count = example_lines(xll, have);
  want_count = doc_block(doc, want);
  check(have_count > 0U, "example UDFs found");
  check(want_count == have_count, "the document block has the lines of the example");
  for (size_t i = 0U; i < have_count && i < want_count; i++) {
    if (strcmp(have[i], want[i]) != 0) {
      (void)fprintf(stderr, "FAIL: document line %lu differs\n  harness: %s\n  document: %s\n", (unsigned long)(i + 1U),
                    have[i], want[i]);
      check(0, "the example line equals the document");
      break;
    }
  }
  for (size_t i = 0U; i < have_count; i++) {
    (void)printf("%s\n", have[i]);
  }
  free(doc);
}

#endif
