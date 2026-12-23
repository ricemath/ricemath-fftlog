/* Own declarations of the Excel C API facts that this add-in uses.
 * Source: the public Excel C API reference (interface facts only, own words).
 * No Microsoft SDK file is used. 64-bit Windows only. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

#if !defined(_WIN64)
#error "excel-xll builds for 64-bit Windows only"
#endif

typedef wchar_t XCHAR;

/* Layout on 64-bit Windows. The value union holds the largest member:
 * a multi array (pointer 8 + two int32 = 16), a sheet reference (WORD, then
 * four int32 = 20 bytes, padded) or an external reference (pointer + id = 16).
 * The union is aligned to 8 (pointers), so it takes 24 bytes. The member
 * xltype (uint32) follows at offset 24. The size is 24 + 4 + 4 padding = 32. */
typedef struct xloper12 XLOPER12;
struct xloper12 {
  union {
    double num;
    XCHAR *str;
    int32_t xbool;
    int32_t err;
    int32_t w;
    struct {
      XLOPER12 *lparray;
      int32_t rows;
      int32_t columns;
    } array;
    unsigned char pad[24];
  } val;
  uint32_t xltype;
};

_Static_assert(sizeof(XLOPER12) == 32U, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24U, "xltype is at offset 24");

enum {
  xltypeNum = 0x0001,
  xltypeStr = 0x0002,
  xltypeBool = 0x0004,
  xltypeRef = 0x0008,
  xltypeErr = 0x0010,
  xltypeMulti = 0x0040,
  xltypeMissing = 0x0080,
  xltypeNil = 0x0100,
  xltypeSRef = 0x0400,
  xltypeInt = 0x0800,
  xlbitXLFree = 0x1000,
  xlbitDLLFree = 0x4000
};

enum {
  xlerrNull = 0,
  xlerrDiv0 = 7,
  xlerrValue = 15,
  xlerrRef = 23,
  xlerrName = 29,
  xlerrNum = 36,
  xlerrNA = 42
};

enum { xlretSuccess = 0, xlretAbort = 1, xlretInvXlfn = 2, xlretInvCount = 4, xlretInvXloper = 8 };

/* Special function numbers carry the bit xlSpecial. */
enum {
  xlSpecial = 0x4000,
  xlFree = 0 | xlSpecial,
  xlCoerce = 2 | xlSpecial,
  xlGetName = 9 | xlSpecial,
  xlfRegister = 149
};

/* The host callback has the form int MdCallBack12(int, XLOPER12 *, int, XLOPER12 **).
 * On 64-bit Windows there is one calling convention, so no attribute is needed. */
typedef int (*Excel12vProc)(int xlfn, XLOPER12 *oper_res, int count, XLOPER12 **opers);

/* The most arguments of one xlfRegister call: 10 fixed items and the argument helps. */
enum { XLL_REGISTER_MAX_ARGS = 32 };

#endif
