<?php

declare(strict_types=1);

namespace RiceMath\Czt;

use FFI\CData;

/**
 * The chirp z-transform and related transforms.
 *
 * A complex list holds pairs: the real part, then the imaginary part.
 * A variance list holds triples: real part, imaginary part, covariance.
 * Each function has a form for double and a form with the suffix F32 for float.
 * Frequencies are in cycles per sample, unless the text says another unit.
 */
final class Czt
{
    private const KINDS = [
        false => ['double', 'rm_czt_complex64', 'rm_czt_variance64', ''],
        true => ['float', 'rm_czt_complex32', 'rm_czt_variance32', '_f32'],
    ];

    private function __construct()
    {
    }

    private static function text(CData $field): string
    {
        $raw = \FFI::string($field, \FFI::sizeof($field));
        $end = strpos($raw, "\0");
        return $end === false ? $raw : substr($raw, 0, $end);
    }

    private static function check(int $status, CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::tryFrom($detail->kind) ?? ErrorKind::tryFrom($status) ?? ErrorKind::Internal;
        throw new CztException($kind, self::text($detail->name), self::text($detail->reason));
    }

    /** @param list<float|int> $values */
    private static function buffer(string $type, array $values, int $min = 1): CData
    {
        $ffi = Native::ffi();
        $buffer = $ffi->new($type . '[' . max(count($values), $min) . ']');
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = (float) $value;
        }
        return $buffer;
    }

    /** Return a typed pointer to the first item of an array buffer. */
    private static function ptr(string $type, CData $buffer): CData
    {
        return Native::ffi()->cast($type . ' *', \FFI::addr($buffer));
    }

    private static function pair(bool $f32, float $re, float $im): CData
    {
        $value = Native::ffi()->new(self::KINDS[$f32][1]);
        $value->re = $re;
        $value->im = $im;
        return $value;
    }

    /** @return list<float> */
    private static function back(CData $buffer, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (float) $buffer[$i];
        }
        return $out;
    }

    private static function nonNegative(int $m): void
    {
        if ($m < 0) {
            throw new CztException(ErrorKind::InvalidInput, 'm', 'must not be negative');
        }
    }

    /**
     * Return the scratch size that czt needs, in complex items.
     *
     * @return int|null null when the size does not fit
     */
    public static function cztScratchLen(int $n, int $m): ?int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('size_t[1]');
        $detail = $ffi->new('rm_czt_detail');
        $status = $ffi->rm_czt_czt_scratch_len($n, $m, self::ptr('size_t', $out), \FFI::addr($detail));
        return $status === 0 ? (int) $out[0] : null;
    }

    /**
     * Call one function of the C library.
     *
     * @param list<float|int|CData> $mid  arguments between the inputs and the output
     * @param list<float>|null      $x    the samples, or null
     * @param list<float>|null      $sd   the standard uncertainties, or null
     * @param int                   $scratchN number of samples for the scratch, or -1 for none
     * @return array{0: list<float>, 1: list<float>}
     */
    private static function run(
        string $base,
        bool $f32,
        ?array $x,
        bool $xComplex,
        ?array $sd,
        array $mid,
        int $m,
        int $width,
        bool $variance,
        int $scratchN,
    ): array {
        self::nonNegative($m);
        [$real, $cplx, $var, $suffix] = self::KINDS[$f32];
        $ffi = Native::ffi();
        $inType = $xComplex ? $cplx : $real;
        $args = [];
        $keep = [];
        foreach ([$x, $sd] as $list) {
            if ($list === null) {
                continue;
            }
            if ($xComplex && count($list) % 2 !== 0) {
                throw new CztException(ErrorKind::Length, 'x', 'must hold pairs of numbers');
            }
            $buffer = self::buffer($real, $list);
            $keep[] = $buffer;
            $args[] = self::ptr($inType, $buffer);
            $args[] = $xComplex ? intdiv(count($list), 2) : count($list);
        }
        array_push($args, ...$mid);
        $out = self::buffer($real, [], $m * $width);
        $keep[] = $out;
        $args[] = self::ptr($width === 1 ? $real : $cplx, $out);
        $args[] = $m;
        $varBuffer = null;
        if ($variance) {
            $varBuffer = self::buffer($real, [], $m * 3);
            $args[] = self::ptr($var, $varBuffer);
            $args[] = $m;
        }
        if ($scratchN >= 0) {
            $count = $scratchN + $m + ($m === 0 ? 0 : (self::cztScratchLen($scratchN, $m) ?? 0));
            $scratch = self::buffer($real, [], 2 * $count);
            $keep[] = $scratch;
            $args[] = self::ptr($cplx, $scratch);
            $args[] = $count;
        }
        $detail = $ffi->new('rm_czt_detail');
        $args[] = \FFI::addr($detail);
        $name = 'rm_czt_' . $base . $suffix;
        self::check($ffi->$name(...$args), $detail);
        return [
            self::back($out, $m * $width),
            $varBuffer === null ? [] : self::back($varBuffer, $m * 3),
        ];
    }

    private static function uncertain(array $pair): Uncertain
    {
        return new Uncertain($pair[0], $pair[1]);
    }

    /** @param list<float> $x */
    private static function pairs(array $x): int
    {
        return intdiv(count($x), 2);
    }

    // ----- double forms -----

    /** Return the transform of x by the defining sum. @param list<float> $x @return list<float> */
    public static function cztDirect(array $x, float $start, float $step, int $m): array
    {
        return self::run('czt_direct', false, $x, true, null, [$start, $step], $m, 2, false, -1)[0];
    }

    /** Return the fast transform of x, by the method of Bluestein. @param list<float> $x @return list<float> */
    public static function czt(array $x, float $start, float $step, int $m): array
    {
        return self::run('czt', false, $x, true, null, [$start, $step], $m, 2, false, self::pairs($x))[0];
    }

    /** Return the transform of x on a spiral. @param list<float> $x @return list<float> */
    public static function cztSpiral(
        array $x,
        float $aRe,
        float $aIm,
        float $wRe,
        float $wIm,
        int $m,
    ): array {
        $mid = [self::pair(false, $aRe, $aIm), self::pair(false, $wRe, $wIm)];
        return self::run('czt_spiral', false, $x, true, null, $mid, $m, 2, false, self::pairs($x))[0];
    }

    /** Return equally spaced frequencies of a band. @return list<float> */
    public static function bandFrequencies(float $low, float $high, bool $includeHigh, int $m): array
    {
        $mid = [$low, $high, $includeHigh ? 1 : 0];
        return self::run('band_frequencies', false, null, false, null, $mid, $m, 1, false, -1)[0];
    }

    /** Return the transform of a real signal in a band. @param list<float> $x @return list<float> */
    public static function zoomFft(
        array $x,
        float $low,
        float $high,
        float $rate,
        bool $includeHigh,
        int $m,
    ): array {
        $mid = [$low, $high, $rate, $includeHigh ? 1 : 0];
        return self::run('zoom_fft', false, $x, false, null, $mid, $m, 2, false, count($x))[0];
    }

    /** Return the fractional Fourier sum of x at alpha. @param list<float> $x @return list<float> */
    public static function frft(array $x, float $alpha): array
    {
        return self::run('frft', false, $x, true, null, [$alpha], self::pairs($x), 2, false, self::pairs($x))[0];
    }

    /** Return the inverse of the fractional sum at alpha = 1/n. @param list<float> $x @return list<float> */
    public static function frftInverse(array $x): array
    {
        return self::run('frft_inverse', false, $x, true, null, [], self::pairs($x), 2, false, self::pairs($x))[0];
    }

    /** Return the transform of complex samples in a band. @param list<float> $x @return list<float> */
    public static function dtftBand(array $x, float $start, float $step, int $m): array
    {
        return self::run('dtft_band', false, $x, true, null, [$start, $step], $m, 2, false, self::pairs($x))[0];
    }

    /** Return the transform of real samples in a band. @param list<float> $x @return list<float> */
    public static function dtftBandReal(array $x, float $start, float $step, int $m): array
    {
        return self::run('dtft_band_real', false, $x, false, null, [$start, $step], $m, 2, false, count($x))[0];
    }

    /** Return rows of length n that share one chirp, transformed. @param list<float> $x @return list<float> */
    public static function cztBatch(array $x, int $n, float $start, float $step, int $m): array
    {
        [$total, $scratch] = self::batchSizes($x, $n, $m);
        return self::run('czt_batch', false, $x, true, null, [$n, $start, $step], $total, 2, false, $scratch)[0];
    }

    /** @param list<float> $x @return array{0: int, 1: int} */
    private static function batchSizes(array $x, int $n, int $m): array
    {
        if ($n <= 0) {
            throw new CztException(ErrorKind::InvalidInput, 'n', 'must be above zero');
        }
        self::nonNegative($m);
        return [intdiv(self::pairs($x), $n) * $m, $n];
    }

    /** Return the fast transform of x with the variance of each output. @param list<float> $x @param list<float> $sd */
    public static function cztU(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        return self::uncertain(self::run('czt_u', false, $x, true, $sd, [$start, $step], $m, 2, true, self::pairs($x)));
    }

    /** Return the fractional Fourier sum with the variance of each output. @param list<float> $x @param list<float> $sd */
    public static function frftU(array $x, array $sd, float $alpha): Uncertain
    {
        $m = self::pairs($x);
        return self::uncertain(self::run('frft_u', false, $x, true, $sd, [$alpha], $m, 2, true, $m));
    }

    /** Return the band transform of complex samples with variance. @param list<float> $x @param list<float> $sd */
    public static function dtftBandU(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        $r = self::run('dtft_band_u', false, $x, true, $sd, [$start, $step], $m, 2, true, self::pairs($x));
        return self::uncertain($r);
    }

    /** Return the band transform of real samples with variance. @param list<float> $x @param list<float> $sd */
    public static function dtftBandRealU(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        $r = self::run('dtft_band_real_u', false, $x, false, $sd, [$start, $step], $m, 2, true, count($x));
        return self::uncertain($r);
    }

    /** Return the transform of a real signal in a band with variance. @param list<float> $x @param list<float> $sd */
    public static function zoomFftU(
        array $x,
        array $sd,
        float $low,
        float $high,
        float $rate,
        bool $includeHigh,
        int $m,
    ): Uncertain {
        $mid = [$low, $high, $rate, $includeHigh ? 1 : 0];
        return self::uncertain(self::run('zoom_fft_u', false, $x, false, $sd, $mid, $m, 2, true, count($x)));
    }

    /** Return the uncertainty of the amplitude and of the phase of a value. */
    public static function amplitudePhaseU(
        float $re,
        float $im,
        float $varRe,
        float $varIm,
        float $cov,
    ): AmplitudePhase {
        return self::amplitudePhase(false, $re, $im, [$varRe, $varIm, $cov]);
    }

    /** @param list<float> $variance */
    private static function amplitudePhase(bool $f32, float $re, float $im, array $variance): AmplitudePhase
    {
        $ffi = Native::ffi();
        [$real, , $var, $suffix] = self::KINDS[$f32];
        $v = $ffi->new($var);
        [$v->re, $v->im, $v->cov] = $variance;
        $amplitude = $ffi->new($real . '[1]');
        $phase = $ffi->new($real . '[1]');
        $detail = $ffi->new('rm_czt_detail');
        $name = 'rm_czt_amplitude_phase_u' . $suffix;
        $status = $ffi->$name(
            self::pair($f32, $re, $im),
            $v,
            self::ptr($real, $amplitude),
            self::ptr($real, $phase),
            \FFI::addr($detail),
        );
        self::check($status, $detail);
        return new AmplitudePhase((float) $amplitude[0], (float) $phase[0]);
    }

    // ----- float forms -----

    /** Return the transform of x by the defining sum, for float. @param list<float> $x @return list<float> */
    public static function cztDirectF32(array $x, float $start, float $step, int $m): array
    {
        return self::run('czt_direct', true, $x, true, null, [$start, $step], $m, 2, false, -1)[0];
    }

    /** Return the fast transform of x, for float. @param list<float> $x @return list<float> */
    public static function cztF32(array $x, float $start, float $step, int $m): array
    {
        return self::run('czt', true, $x, true, null, [$start, $step], $m, 2, false, self::pairs($x))[0];
    }

    /** Return the transform of x on a spiral, for float. @param list<float> $x @return list<float> */
    public static function cztSpiralF32(
        array $x,
        float $aRe,
        float $aIm,
        float $wRe,
        float $wIm,
        int $m,
    ): array {
        $mid = [self::pair(true, $aRe, $aIm), self::pair(true, $wRe, $wIm)];
        return self::run('czt_spiral', true, $x, true, null, $mid, $m, 2, false, self::pairs($x))[0];
    }

    /** Return equally spaced frequencies of a band, for float. @return list<float> */
    public static function bandFrequenciesF32(float $low, float $high, bool $includeHigh, int $m): array
    {
        $mid = [$low, $high, $includeHigh ? 1 : 0];
        return self::run('band_frequencies', true, null, false, null, $mid, $m, 1, false, -1)[0];
    }

    /** Return the transform of a real signal in a band, for float. @param list<float> $x @return list<float> */
    public static function zoomFftF32(
        array $x,
        float $low,
        float $high,
        float $rate,
        bool $includeHigh,
        int $m,
    ): array {
        $mid = [$low, $high, $rate, $includeHigh ? 1 : 0];
        return self::run('zoom_fft', true, $x, false, null, $mid, $m, 2, false, count($x))[0];
    }

    /** Return the fractional Fourier sum of x at alpha, for float. @param list<float> $x @return list<float> */
    public static function frftF32(array $x, float $alpha): array
    {
        return self::run('frft', true, $x, true, null, [$alpha], self::pairs($x), 2, false, self::pairs($x))[0];
    }

    /** Return the inverse of the fractional sum, for float. @param list<float> $x @return list<float> */
    public static function frftInverseF32(array $x): array
    {
        return self::run('frft_inverse', true, $x, true, null, [], self::pairs($x), 2, false, self::pairs($x))[0];
    }

    /** Return the transform of complex samples in a band, for float. @param list<float> $x @return list<float> */
    public static function dtftBandF32(array $x, float $start, float $step, int $m): array
    {
        return self::run('dtft_band', true, $x, true, null, [$start, $step], $m, 2, false, self::pairs($x))[0];
    }

    /** Return the transform of real samples in a band, for float. @param list<float> $x @return list<float> */
    public static function dtftBandRealF32(array $x, float $start, float $step, int $m): array
    {
        return self::run('dtft_band_real', true, $x, false, null, [$start, $step], $m, 2, false, count($x))[0];
    }

    /** Return rows that share one chirp, transformed, for float. @param list<float> $x @return list<float> */
    public static function cztBatchF32(array $x, int $n, float $start, float $step, int $m): array
    {
        [$total, $scratch] = self::batchSizes($x, $n, $m);
        return self::run('czt_batch', true, $x, true, null, [$n, $start, $step], $total, 2, false, $scratch)[0];
    }

    /** Return the fast transform with variance, for float. @param list<float> $x @param list<float> $sd */
    public static function cztUF32(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        return self::uncertain(self::run('czt_u', true, $x, true, $sd, [$start, $step], $m, 2, true, self::pairs($x)));
    }

    /** Return the fractional Fourier sum with variance, for float. @param list<float> $x @param list<float> $sd */
    public static function frftUF32(array $x, array $sd, float $alpha): Uncertain
    {
        $m = self::pairs($x);
        return self::uncertain(self::run('frft_u', true, $x, true, $sd, [$alpha], $m, 2, true, $m));
    }

    /** Return the band transform of complex samples with variance, for float. @param list<float> $x @param list<float> $sd */
    public static function dtftBandUF32(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        $r = self::run('dtft_band_u', true, $x, true, $sd, [$start, $step], $m, 2, true, self::pairs($x));
        return self::uncertain($r);
    }

    /** Return the band transform of real samples with variance, for float. @param list<float> $x @param list<float> $sd */
    public static function dtftBandRealUF32(array $x, array $sd, float $start, float $step, int $m): Uncertain
    {
        $r = self::run('dtft_band_real_u', true, $x, false, $sd, [$start, $step], $m, 2, true, count($x));
        return self::uncertain($r);
    }

    /** Return the transform of a real signal in a band with variance, for float. @param list<float> $x @param list<float> $sd */
    public static function zoomFftUF32(
        array $x,
        array $sd,
        float $low,
        float $high,
        float $rate,
        bool $includeHigh,
        int $m,
    ): Uncertain {
        $mid = [$low, $high, $rate, $includeHigh ? 1 : 0];
        return self::uncertain(self::run('zoom_fft_u', true, $x, false, $sd, $mid, $m, 2, true, count($x)));
    }

    /** Return the uncertainty of the amplitude and of the phase of a value, for float. */
    public static function amplitudePhaseUF32(
        float $re,
        float $im,
        float $varRe,
        float $varIm,
        float $cov,
    ): AmplitudePhase {
        return self::amplitudePhase(true, $re, $im, [$varRe, $varIm, $cov]);
    }
}
