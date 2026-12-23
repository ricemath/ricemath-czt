/* .Call glue between R and the C library of capi/. One entry point; R/czt.R picks the function. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>

#include "ricemath_czt.h"

enum { F_DIRECT = 1, F_CZT, F_SPIRAL, F_BAND, F_ZOOM, F_FRFT, F_FRFTINV, F_DTFT,
       F_BATCH, F_AMP, F_SCRATCH };

static const double DUMMY[4] = {0.0, 0.0, 0.0, 0.0};

/* R gives a bad address for an empty vector, so an empty input gets a valid one. */
static const double *rptr(SEXP x)
{
    if (XLENGTH(x) == 0) {
        return DUMMY;
    }
    return TYPEOF(x) == CPLXSXP ? (const double *) COMPLEX(x) : REAL(x);
}

static size_t scratch_items(size_t n, size_t m)
{
    size_t sl = 0;
    rm_czt_detail d;
    if (m != 0 && n != 0 && rm_czt_czt_scratch_len(n, m, &sl, &d) != 0) {
        sl = 0;
    }
    return n + m + sl;
}

SEXP rmczt_run(SEXP id_, SEXP x_, SEXP sd_, SEXP par_, SEXP flag_, SEXP m_, SEXP n_)
{
    const int id = asInteger(id_);
    const size_t m = (size_t) asReal(m_);
    const size_t nrow = (size_t) asReal(n_);
    const size_t xlen = (size_t) XLENGTH(x_);
    const int has_sd = sd_ != R_NilValue;
    const double *par = REAL(par_);
    const int32_t flag = (int32_t) asInteger(flag_);
    const int is_cplx = TYPEOF(x_) == CPLXSXP;
    const double *x = rptr(x_);
    const double *sd = has_sd ? rptr(sd_) : DUMMY;
    const size_t sdlen = has_sd ? (size_t) XLENGTH(sd_) : 0;
    const size_t items = scratch_items(id == F_BATCH ? nrow : xlen, m);
    rm_czt_detail d;
    int32_t status = RM_CZT_STATUS_INTERNAL;
    SEXP value = R_NilValue, variance = R_NilValue;
    size_t k;

    memset(&d, 0, sizeof d);
    rm_czt_complex64 *out = (rm_czt_complex64 *) R_alloc(m + 1, sizeof *out);
    rm_czt_variance64 *var = (rm_czt_variance64 *) R_alloc(m + 1, sizeof *var);
    rm_czt_complex64 *scr = (rm_czt_complex64 *) R_alloc(items + 1, sizeof *scr);
    double *dout = (double *) R_alloc(m + 2, sizeof *dout);
    const rm_czt_complex64 *cx = (const rm_czt_complex64 *) x;
    const rm_czt_complex64 *csd = (const rm_czt_complex64 *) sd;
    int real_value = 0;

    switch (id) {
    case F_DIRECT:
        status = rm_czt_czt_direct(cx, xlen, par[0], par[1], out, m, &d);
        break;
    case F_CZT:
        status = has_sd ? rm_czt_czt_u(cx, xlen, csd, sdlen, par[0], par[1], out, m, var, m, scr, items, &d)
                        : rm_czt_czt(cx, xlen, par[0], par[1], out, m, scr, items, &d);
        break;
    case F_SPIRAL: {
        rm_czt_complex64 a = {par[0], par[1]};
        rm_czt_complex64 w = {par[2], par[3]};
        status = rm_czt_czt_spiral(cx, xlen, a, w, out, m, scr, items, &d);
        break;
    }
    case F_BAND:
        real_value = 1;
        status = rm_czt_band_frequencies(par[0], par[1], flag, dout, m, &d);
        break;
    case F_ZOOM:
        status = has_sd ? rm_czt_zoom_fft_u(x, xlen, sd, sdlen, par[0], par[1], par[2], flag, out, m, var, m, scr, items, &d)
                        : rm_czt_zoom_fft(x, xlen, par[0], par[1], par[2], flag, out, m, scr, items, &d);
        break;
    case F_FRFT:
        status = has_sd ? rm_czt_frft_u(cx, xlen, csd, sdlen, par[0], out, m, var, m, scr, items, &d)
                        : rm_czt_frft(cx, xlen, par[0], out, m, scr, items, &d);
        break;
    case F_FRFTINV:
        status = rm_czt_frft_inverse(cx, xlen, out, m, scr, items, &d);
        break;
    case F_DTFT:
        if (is_cplx) {
            status = has_sd ? rm_czt_dtft_band_u(cx, xlen, csd, sdlen, par[0], par[1], out, m, var, m, scr, items, &d)
                            : rm_czt_dtft_band(cx, xlen, par[0], par[1], out, m, scr, items, &d);
        } else {
            status = has_sd ? rm_czt_dtft_band_real_u(x, xlen, sd, sdlen, par[0], par[1], out, m, var, m, scr, items, &d)
                            : rm_czt_dtft_band_real(x, xlen, par[0], par[1], out, m, scr, items, &d);
        }
        break;
    case F_BATCH:
        status = rm_czt_czt_batch(cx, xlen, nrow, par[0], par[1], out, m, scr, items, &d);
        break;
    case F_AMP: {
        rm_czt_complex64 v = {par[0], par[1]};
        rm_czt_variance64 vv = {x[0], x[1], x[2]};
        double amp = 0.0, ph = 0.0;
        real_value = 1;
        status = rm_czt_amplitude_phase_u(v, vv, &amp, &ph, &d);
        dout[0] = amp;
        dout[1] = ph;
        break;
    }
    case F_SCRATCH: {
        size_t sl = 0;
        real_value = 1;
        status = rm_czt_czt_scratch_len(nrow, m, &sl, &d);
        dout[0] = status == 0 ? (double) sl : NA_REAL;
        status = 0;
        break;
    }
    default:
        break;
    }

    if (status == 0 && !real_value) {
        value = PROTECT(allocVector(CPLXSXP, (R_xlen_t) m));
        for (k = 0; k < m; k++) {
            COMPLEX(value)[k].r = out[k].re;
            COMPLEX(value)[k].i = out[k].im;
        }
    } else if (status == 0) {
        const size_t cnt = id == F_AMP ? 2 : (id == F_SCRATCH ? 1 : m);
        value = PROTECT(allocVector(REALSXP, (R_xlen_t) cnt));
        memcpy(REAL(value), dout, cnt * sizeof(double));
    } else {
        value = PROTECT(R_NilValue);
    }
    if (status == 0 && !real_value && has_sd) {
        variance = PROTECT(allocMatrix(REALSXP, (int) m, 3));
        for (k = 0; k < m; k++) {
            REAL(variance)[k] = var[k].re;
            REAL(variance)[m + k] = var[k].im;
            REAL(variance)[2 * m + k] = var[k].cov;
        }
    } else {
        variance = PROTECT(R_NilValue);
    }
    SEXP res = PROTECT(allocVector(VECSXP, 5));
    char msg[64];
    msg[0] = '\0';
    if (status != 0) {
        (void) rm_czt_status_message(status, msg, sizeof msg);
    }
    d.name[sizeof d.name - 1] = '\0';
    d.reason[sizeof d.reason - 1] = '\0';
    SET_VECTOR_ELT(res, 0, ScalarInteger((int) status));
    SET_VECTOR_ELT(res, 1, mkString(status == 0 ? "" : d.name));
    SET_VECTOR_ELT(res, 2, mkString(status == 0 ? "" : (d.reason[0] ? d.reason : msg)));
    SET_VECTOR_ELT(res, 3, value);
    SET_VECTOR_ELT(res, 4, variance);
    UNPROTECT(3);
    return res;
}

static const R_CallMethodDef CALLS[] = {
    {"rmczt_run", (DL_FUNC) &rmczt_run, 7},
    {NULL, NULL, 0}};

void R_init_ricemathczt(DllInfo *info)
{
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
