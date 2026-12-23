/* Own declarations of the Excel C API, for 64-bit Windows only (the XLL is a 64-bit DLL).
 * Source: the public C API reference (interface facts only, see PROVENANCE.md).
 * This file is not the Microsoft SDK header and holds no text of it. */
#ifndef XLL_ABI_H
#define XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

#ifndef _WIN64
#error "excel-xll: 64-bit Windows only"
#endif

/* A character of an Excel string: 16 bits. A string is a counted string: item 0 is the length. */
typedef unsigned short XCHAR;

typedef struct xloper12 XLOPER12;

/* The cell block of an array: first cell, row count, column count. */
struct xl_array12 {
    XLOPER12 *lparray;
    int32_t rows;
    int32_t columns;
};

/* The members that this XLL uses. `pad` fixes the union at 24 bytes: the largest documented member
 * (a multi-area reference: pointer 8 bytes + sheet id 8 bytes = 16 bytes; a single-area reference
 * needs 2 + 16 bytes, aligned to 20) and the 8-byte alignment of the pointer and the double make 24. */
struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct xl_array12 array;
        unsigned char pad[24];
    } val;
    uint32_t xltype;
};

/* Size: 24 bytes of union + 4 bytes of xltype + 4 bytes of tail padding = 32 bytes.
 * The type code sits behind the union, at offset 24. */
_Static_assert(sizeof(XLOPER12) == 32U, "XLOPER12 must have 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24U, "xltype must sit at offset 24");
_Static_assert(sizeof(XCHAR) == 2U, "XCHAR must have 16 bits");

/* Type codes. */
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
    xltypeInt = 0x0800
};

/* Flags above the type code: Excel frees the data (XLFree) or the DLL frees it (DLLFree). */
enum { xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000, xltypeMask = 0x0FFF };

/* Error codes. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum { xlretSuccess = 0, xlretAbort = 1, xlretInvXlfn = 2, xlretInvCount = 4, xlretInvXloper = 8, xlretFailed = 32 };

/* Function numbers. Special numbers have the bit xlSpecial set: xlCoerce, xlFree and xlGetName. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = 0 | xlSpecial,
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

/* The call back that Excel exports from its own process: MdCallBack12.
 * xlfn: function number; coper: operand count; opers: operand pointers; res: result. */
typedef int(__stdcall *xl_callback12)(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res);

#endif
