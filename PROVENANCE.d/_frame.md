# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Rabiner, Schafer and Rader 1969; Bluestein 1970; Bailey and Swarztrauber 1991, as recalled (`read: none`). scipy (BSD-3-Clause) `scipy.signal.czt`: documentation only.

`read: none` means that no text of the source was read for the seed.

## Not permitted

FFTW and every other GPL code: do not read or copy it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public documentation | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
<!-- parts -->
