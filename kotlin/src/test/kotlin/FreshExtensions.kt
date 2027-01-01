import com.ricemath.czt.kotlin.*
import java.io.File
import kotlin.math.abs
import kotlin.math.pow

/** Given independent mpmath rows, when each extension runs, then all numeric fields agree. */
fun freshExtensions() {
    val root = File(System.getProperty("repo.root", "."))
    for (single in listOf(false, true)) {
        val counts = mutableMapOf<String, Int>()
        for (line in File(root, "tests/sverif/generated/fresh_points.tsv").readLines()) {
            val row = line.split('\t')
            val name = row[0]
            if (!name.endsWith("_u")) continue
            val a = row[1].split(';')
            val want = row[2].split(',').map { it.toDouble() }
            val epsilon = 2.0.pow(if (single) -23 else -52)
            val got: List<Double>
            val bound: Double
            if (name == "amplitude_phase_u") {
                val p = a.map { it.toDouble() }
                got = if (single) {
                    val r = amplitudePhaseU(p[0].toFloat(), p[1].toFloat(), p[2].toFloat(), p[3].toFloat(), p[4].toFloat())
                    listOf(r.amplitude.toDouble(), r.phase.toDouble())
                } else {
                    val r = amplitudePhaseU(p[0], p[1], p[2], p[3], p[4])
                    listOf(r.amplitude, r.phase)
                }
                bound = 64 * epsilon
            } else {
                val start = a[0].toDouble()
                val step = a[1].toDouble()
                val m = a[2].toInt()
                val pairs = a[3].split(',').map { it.toDouble() }
                val sig = a[4].split(',').map { it.toDouble() }
                val real = name in listOf("dtft_band_real_u", "zoom_fft_u")
                val x = pairs.filterIndexed { i, _ -> !real || i % 2 == 0 }.toDoubleArray()
                val sd = sig.filterIndexed { i, _ -> !real || i % 2 == 0 }.toDoubleArray()
                if (single) {
                    val xf = x.map { it.toFloat() }.toFloatArray()
                    val sf = sd.map { it.toFloat() }.toFloatArray()
                    val u = when (name) {
                        "czt_u" -> cztU(xf, sf, start.toFloat(), step.toFloat(), m)
                        "frft_u" -> frftU(xf, sf, step.toFloat())
                        "dtft_band_u" -> dtftBandU(xf, sf, start.toFloat(), step.toFloat(), m)
                        "dtft_band_real_u" -> dtftBandRealU(xf, sf, start.toFloat(), step.toFloat(), m)
                        "zoom_fft_u" -> zoomFftU(xf, sf, start.toFloat(), (start + m * step).toFloat(), 1f, false, m)
                        else -> error(name)
                    }
                    got = (u.values + u.variance).map { it.toDouble() }
                } else {
                    val u = when (name) {
                        "czt_u" -> cztU(x, sd, start, step, m)
                        "frft_u" -> frftU(x, sd, step)
                        "dtft_band_u" -> dtftBandU(x, sd, start, step, m)
                        "dtft_band_real_u" -> dtftBandRealU(x, sd, start, step, m)
                        "zoom_fft_u" -> zoomFftU(x, sd, start, start + m * step, 1.0, false, m)
                        else -> error(name)
                    }
                    got = (u.values + u.variance).toList()
                }
                bound = maxOf(1.0, row[4].toDouble()) * 32 * (pairs.size / 2 + 1) * (m + 1) * epsilon
            }
            check(got.size == want.size) { "size of $name" }
            for (i in want.indices) check(abs(got[i] - want[i]) <= bound) { "mpmath $name field $i" }
            counts[name] = (counts[name] ?: 0) + 1
        }
        check(counts.size == 6 && counts.values.all { it == 20 }) { "all extension rows" }
    }
    println("Kotlin independent extensions PASS")
}
