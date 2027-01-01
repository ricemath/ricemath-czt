import com.ricemath.czt.kotlin.CztException
import com.ricemath.czt.kotlin.ErrorKind
import com.ricemath.czt.kotlin.amplitudePhaseU
import com.ricemath.czt.kotlin.bandFrequencies
import com.ricemath.czt.kotlin.czt
import com.ricemath.czt.kotlin.cztScratchLen
import com.ricemath.czt.kotlin.cztSpiral
import com.ricemath.czt.kotlin.cztU
import com.ricemath.czt.kotlin.zoomFft
import java.io.File
import java.lang.reflect.Modifier
import kotlin.math.abs
import kotlin.math.pow
import kotlin.system.exitProcess

private val root = File(System.getProperty("repo.root", "."))

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(snake: String): String {
    val out = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') {
            up = true
        } else {
            out.append(if (up) c.uppercaseChar() else c)
            up = false
        }
    }
    return out.toString()
}

/** The function names of the C headers, read when the test runs. */
private fun headerNames(): List<String> {
    val dir = File(root, "capi/include")
    val pattern = Regex("^\\w+\\s+\\**rm_czt_(\\w+)\\(", RegexOption.MULTILINE)
    val names = (dir.listFiles { f -> f.name.endsWith(".h") } ?: emptyArray())
        .sortedBy { it.name }
        .flatMap { f -> pattern.findAll(f.readText()).map { it.groupValues[1] }.toList() }
    check(names.isNotEmpty(), "no function name found in the C headers")
    return names
}

private fun exceptions(): Map<String, String> {
    val map = HashMap<String, String>()
    for (line in File(root, "kotlin/not-in-this-package.tsv").readLines()) {
        if (line.isBlank() || line.startsWith("#")) continue
        val parts = line.split("\t", limit = 2)
        check(parts.size == 2 && parts[1].isNotBlank(), "a line of not-in-this-package.tsv has no reason: $line")
        map[parts[0]] = parts[1]
    }
    return map
}

private fun hasWrapper(name: String): Boolean {
    val f32 = name.endsWith("_f32")
    val base = camel(if (f32) name.dropLast(4) else name)
    val cls = Class.forName("com.ricemath.czt.kotlin.CztKt")
    return cls.methods.any { m ->
        m.name == base && Modifier.isStatic(m.modifiers) &&
            (m.parameterTypes.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java } == f32)
    }
}

/** Given each function of the headers, then it has a Kotlin call or a line with a reason. */
private fun coverage() {
    val skip = exceptions()
    val missing = headerNames().filter { !hasWrapper(it) && it !in skip }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
}

private fun numbers(text: String): DoubleArray =
    if (text.isEmpty()) DoubleArray(0) else text.split(",").map { it.toDouble() }.toDoubleArray()

private fun realParts(pairs: DoubleArray) = DoubleArray(pairs.size / 2) { pairs[2 * it] }

private fun narrow(v: DoubleArray) = FloatArray(v.size) { v[it].toFloat() }

private fun widen(v: FloatArray) = DoubleArray(v.size) { v[it].toDouble() }

/** Given the fixtures that the Java test uses, when Kotlin replays them, then the values agree. */
private fun replay() {
    val lines = File(root, "tests/fixtures/values.tsv").readLines()
    val replayed = HashSet<String>()
    var rows = 0
    for (f32 in listOf(false, true)) {
        val epsilon = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
        for (line in lines.subList(2, lines.size)) {
            if (line.isEmpty()) continue
            val row = line.split("\t")
            check(row[2].isEmpty(), "error rows are not replayed")
            val a = row[1].split(";")
            val v = a.filter { !it.contains(",") && it.isNotEmpty() }.map { it.toDouble() }
            val scale = if (row[4].isEmpty()) 0.0 else row[4].toDouble()
            val expected = numbers(row[3])
            val got: DoubleArray
            val bound: Double
            when (row[0]) {
                "czt" -> {
                    val x = numbers(a[3])
                    val m = v[2].toInt()
                    got = if (f32) widen(czt(narrow(x), v[0].toFloat(), v[1].toFloat(), m)) else czt(x, v[0], v[1], m)
                    bound = scale * 32 * (x.size / 2 + 1)
                }
                "czt_spiral" -> {
                    val x = numbers(a[5])
                    val m = v[4].toInt()
                    got = if (f32) {
                        widen(cztSpiral(narrow(x), v[0].toFloat(), v[1].toFloat(), v[2].toFloat(), v[3].toFloat(), m))
                    } else {
                        cztSpiral(x, v[0], v[1], v[2], v[3], m)
                    }
                    bound = scale * 16 * (x.size / 2) * (m + 1)
                }
                "zoom_fft" -> {
                    val x = realParts(numbers(a[5]))
                    val m = v[3].toInt()
                    val include = v[4] == 1.0
                    got = if (f32) {
                        widen(zoomFft(narrow(x), v[0].toFloat(), v[1].toFloat(), v[2].toFloat(), include, m))
                    } else {
                        zoomFft(x, v[0], v[1], v[2], include, m)
                    }
                    bound = scale * 32 * (x.size + 1)
                }
                "band_frequencies" -> {
                    val m = v[2].toInt()
                    val include = a[3].toInt() == 1
                    got = if (f32) {
                        widen(bandFrequencies(v[0].toFloat(), v[1].toFloat(), include, m))
                    } else {
                        bandFrequencies(v[0], v[1], include, m)
                    }
                    bound = v[1] * 4
                }
                else -> throw AssertionError("unknown function ${row[0]}")
            }
            replayed.add(row[0])
            check(got.size == expected.size, "length of row ${row[0]}")
            for (i in got.indices) {
                check(abs(got[i] - expected[i]) <= bound * epsilon, "${row[0]} differs at $i: ${got[i]} and ${expected[i]}")
            }
            rows++
        }
    }
    check(rows > 180, "too few rows replayed: $rows")
    val replayedCamel = replayed.map { camel(it) }.toSet()
    for (name in headerNames().filter { !it.endsWith("_f32") }.map { camel(it) }.filter { it !in replayedCamel }) {
        println("no replay data: $name (reason: the fixture file tests/fixtures/values.tsv has no rows for it)")
    }
    println("replayed $rows rows of ${replayed.sorted()}")
}

private fun rejects(kind: ErrorKind, argument: String, call: () -> Unit) {
    try {
        call()
    } catch (error: CztException) {
        check(
            error.kind() == kind && error.argument() == argument && error.reason().isNotEmpty(),
            "wrong error: ${error.message}",
        )
        check(error.message!!.contains(argument), "message lacks the argument")
        return
    }
    throw AssertionError("no error for $argument")
}

/** Given input that the C library rejects, then an exception names the kind and its fields. */
private fun errors() {
    rejects(ErrorKind.INVALID_INPUT, "step") { czt(doubleArrayOf(1.0, 0.0), start = 0.0, step = 2.0, m = 1) }
    rejects(ErrorKind.INVALID_INPUT, "step") { czt(floatArrayOf(1f, 0f), step = 2f, m = 1) }
    rejects(ErrorKind.INVALID_INPUT, "low") { bandFrequencies(low = -1.0, high = 1.0, includeHigh = true, m = 3) }
    rejects(ErrorKind.LENGTH, "x") { czt(doubleArrayOf(1.0), step = 0.5, m = 1) }
    check(cztScratchLen(1L shl 62, 1L shl 62) == null || cztScratchLen(Long.MAX_VALUE, Long.MAX_VALUE) == null, "overflow gives null")
    check(cztScratchLen(5, 4) == 16L, "scratch of 5 and 4")
    val u = cztU(doubleArrayOf(1.0, 0.0, 1.0, 0.0), doubleArrayOf(0.5, 0.5, 0.5, 0.5), step = 0.25, m = 2)
    check(u.values.size == 4 && u.variance.size == 6 && abs(u.variance[0] - 0.5) < 1e-12, "named result of cztU")
    val p = amplitudePhaseU(re = 10.0, varRe = 0.01, varIm = 0.04)
    check(abs(p.amplitude - 0.1) < 1e-12 && abs(p.phase - 0.02) < 1e-12, "uncertainty of 10")
}

/** Given the page, then it has no preparation line and names each header function. */
private fun page() {
    val text = File(root, "kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page still says: in preparation")
    val skip = exceptions()
    for (name in headerNames()) {
        val base = camel(if (name.endsWith("_f32")) name.dropLast(4) else name)
        val token = if (name in skip) "rm_czt_$name" else base
        check(text.contains("`$token"), "the page does not name $token")
    }
}

fun main(args: Array<String>) {
    val name = args.firstOrNull() ?: run {
        System.err.println("usage: TestMain coverage|replay|errors|page")
        exitProcess(2)
    }
    when (name) {
        "coverage" -> coverage()
        "replay" -> { replay(); freshExtensions() }
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test: $name")
    }
    println("kotlin test $name passed")
}
