/* The UDFs of the XLL, one line each:
 * UDF(name, C function, Excel name, shape, type text, argument names, function help, argument help)
 * The C function is called as rm_czt_<name>. Argument help items are separated by '|'. */
UDF(direct, rm_czt_czt_direct, "CZT.DIRECT", DIRECT, "QQBBB$", "x,start,step,m",
    "Chirp z-transform by the defining sum. Two columns (real, imaginary), one row for each output point.",
    "Complex samples: real and imaginary columns|First frequency, cycles per sample, -1 to 1|"
    "Frequency step, cycles per sample, -1 to 1|Number of output points, a whole number")
UDF(scratch_len, rm_czt_czt_scratch_len, "CZT.SCRATCH_LEN", LEN, "QBB$", "n,m",
    "Number of complex scratch items of the fast transform. #NUM! when n or m is 0.",
    "Number of input samples, a whole number|Number of output points, a whole number")
UDF(czt, rm_czt_czt, "CZT.CZT", FAST, "QQBBB$", "x,start,step,m",
    "Fast chirp z-transform. Two columns (real, imaginary), one row for each output point.",
    "Complex samples: real and imaginary columns|First frequency, cycles per sample|"
    "Frequency step, cycles per sample|Number of output points, a whole number")
UDF(czt_batch, rm_czt_czt_batch, "CZT.CZT_BATCH", BATCH, "QQBBBB$", "x,n,start,step,m",
    "Fast chirp z-transform of rows of n samples. Two columns (real, imaginary), all output rows in turn.",
    "Complex samples of all rows|Samples in one input row, a whole number|First frequency, cycles per sample|"
    "Frequency step, cycles per sample|Output points in one row, a whole number")
