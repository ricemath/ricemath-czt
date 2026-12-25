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
UDF(frft, rm_czt_frft, "CZT.FRFT", FRFT, "QQBB$", "x,alpha,m",
    "Fractional Fourier sum. Two columns (real, imaginary), one row for each output point.",
    "Complex samples: real and imaginary columns|Cycles per sample and output index|Number of output points, a whole number")
UDF(frft_inverse, rm_czt_frft_inverse, "CZT.FRFT_INVERSE", INVERSE, "QQ$", "x",
    "Inverse of the fractional Fourier sum at alpha = 1/n. Two columns (real, imaginary), one row for each sample.",
    "Spectrum: real and imaginary columns")
UDF(dtft_band, rm_czt_dtft_band, "CZT.DTFT_BAND", FAST, "QQBBB$", "x,start,step,m",
    "Spectrum of complex samples in a band. Two columns (real, imaginary), one row for each output point.",
    "Complex samples: real and imaginary columns|First frequency, cycles per sample|"
    "Frequency step, cycles per sample|Number of output points, a whole number")
UDF(dtft_band_real, rm_czt_dtft_band_real, "CZT.DTFT_BAND_REAL", REAL_BAND, "QQBBB$", "x,start,step,m",
    "Spectrum of real samples in a band. Two columns (real, imaginary), one row for each output point.",
    "Real samples, one column|First frequency, cycles per sample|"
    "Frequency step, cycles per sample|Number of output points, a whole number")
UDF(dtft_band_real_u, rm_czt_dtft_band_real_u, "CZT.DTFT_BAND_REAL_U", UNC_REAL_BAND, "QQQBBB$", "x,std_dev,start,step,m",
    "Spectrum of real samples in a band, with the variance of each output. Five columns (real, imaginary, variance of real, variance of imaginary, covariance), one row for each output point.",
    "Real samples, one column|Standard deviation of each sample, one column|First frequency, cycles per sample|"
    "Frequency step, cycles per sample|Number of output points, a whole number")
UDF(czt_spiral, rm_czt_czt_spiral, "CZT.CZT_SPIRAL", SPIRAL, "QQQQB$", "x,a,w,m",
    "Chirp z-transform on a spiral z = a w^-k. Two columns (real, imaginary), one row for each output point.",
    "Complex samples: real and imaginary columns|Start point a: real and imaginary cells, not zero|"
    "Ratio w: real and imaginary cells, not zero|Number of output points, a whole number")
UDF(band_frequencies, rm_czt_band_frequencies, "CZT.BAND_FREQUENCIES", BAND, "QBBBB$", "low,high,m,include_high",
    "Equally spaced frequencies of a band. One column, one row for each frequency.",
    "Lower edge, in the unit of the sampling rate|Upper edge, in the same unit|"
    "Number of frequencies, a whole number|Not 0 to include the upper edge")
UDF(zoom_fft, rm_czt_zoom_fft, "CZT.ZOOM_FFT", ZOOM, "QQBBBBB$", "x,low,high,rate,m,include_high",
    "Transform of a real signal in a band. Two columns (real, imaginary), one row for each output point.",
    "Real samples|Lower edge, in the unit of the rate|Upper edge, in the same unit|Sampling rate|"
    "Number of output points, a whole number|Not 0 to include the upper edge")
UDF(czt_u, rm_czt_czt_u, "CZT.CZT_U", UNC_CZT, "QQQBBB$", "x,std_dev,start,step,m",
    "Fast chirp z-transform with variance. Columns: real, imaginary, variance of real, variance of imaginary, covariance.",
    "Complex samples: real and imaginary columns|Standard deviation of each sample: real and imaginary columns|"
    "First frequency, cycles per sample|Frequency step, cycles per sample|Number of output points, a whole number")
UDF(frft_u, rm_czt_frft_u, "CZT.FRFT_U", UNC_FRFT, "QQQBB$", "x,std_dev,alpha,m",
    "Fractional Fourier sum with variance. Columns: real, imaginary, variance of real, variance of imaginary, covariance.",
    "Complex samples: real and imaginary columns|Standard deviation of each sample: real and imaginary columns|"
    "Cycles per sample and output index|Number of output points, a whole number")
UDF(dtft_band_u, rm_czt_dtft_band_u, "CZT.DTFT_BAND_U", UNC_CZT, "QQQBBB$", "x,std_dev,start,step,m",
    "Band spectrum with variance. Columns: real, imaginary, variance of real, variance of imaginary, covariance.",
    "Complex samples: real and imaginary columns|Standard deviation of each sample: real and imaginary columns|"
    "First frequency, cycles per sample|Frequency step, cycles per sample|Number of output points, a whole number")
UDF(zoom_fft_u, rm_czt_zoom_fft_u, "CZT.ZOOM_FFT_U", UNC_ZOOM, "QQQBBBBB$", "x,std_dev,low,high,rate,m,include_high",
    "Band transform of a real signal with variance. Columns: real, imaginary, variance of real, variance of imaginary, covariance.",
    "Real samples|Standard deviation of each sample|Lower edge, in the unit of the rate|Upper edge, in the same unit|"
    "Sampling rate|Number of output points, a whole number|Not 0 to include the upper edge")
UDF(amplitude_phase_u, rm_czt_amplitude_phase_u, "CZT.AMPLITUDE_PHASE_U", AMP, "QQQ$", "value,variance",
    "Amplitude and phase (radians) of a complex value with its variance. One row, two columns.",
    "Value: real and imaginary cells|Variance: real, imaginary and covariance cells")
