# worker notes demand-6eb739c9c887407a8b5c61fbd6ffc0ac
- Plan: add dtft_band_real to excel/, perl/, excel-xll/ following existing sibling functions; tests first.
- Check C header for band real names; check existing folder function lists.
- coverage test added in excel/tests; verifying
- Found: dtft_band_real present in excel (dtftBandReal), perl (Czt.pm), excel-xll (udf_list.h). Added excel coverage test + changelog. Open: czt_direct missing in excel (exception marked open).
