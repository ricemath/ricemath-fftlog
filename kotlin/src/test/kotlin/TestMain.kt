import com.ricemath.fftlog.kotlin.Complex
import com.ricemath.fftlog.kotlin.ComplexF32
import com.ricemath.fftlog.kotlin.Fftlog
import com.ricemath.fftlog.kotlin.FftlogException
import com.ricemath.fftlog.kotlin.MellinUncertainty
import com.ricemath.fftlog.kotlin.MellinUncertaintyF32
import com.ricemath.fftlog.kotlin.RealUncertainty
import com.ricemath.fftlog.kotlin.RealUncertaintyF32
import java.io.File
import java.util.concurrent.TimeUnit
import kotlin.math.abs
import kotlin.math.exp
import kotlin.math.ulp

// Tests of the Kotlin package. Run: java ... TestMainKt <coverage|replay|errors|page>.

private const val HEADER = "capi/include/ricemath_fftlog.h"
private const val PAGE = "kotlin/README.md"
private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/fftlog/kotlin"
private const val MISSING = "kotlin/not-in-this-package.tsv"
private const val FIXTURES = "tests/fixtures/values.tsv"

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun numbers(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

private fun floats(text: String): FloatArray = text.split(",").map { it.toFloat() }.toFloatArray()

private fun near(got: DoubleArray, want: DoubleArray, tolerance: Double, context: String) {
    check(got.size == want.size, "$context length")
    for (i in got.indices) {
        check(abs(got[i] - want[i]) <= tolerance, "$context [$i]: ${got[i]} != ${want[i]}")
    }
}

private fun flatten(result: Any): DoubleArray = when (result) {
    is Number -> doubleArrayOf(result.toDouble())
    is Boolean -> doubleArrayOf(if (result) 1.0 else 0.0)
    is DoubleArray -> result
    is FloatArray -> DoubleArray(result.size) { result[it].toDouble() }
    is Complex -> doubleArrayOf(result.re, result.im)
    is ComplexF32 -> doubleArrayOf(result.re.toDouble(), result.im.toDouble())
    is Array<*> -> result.flatMap { flatten(it!!).toList() }.toDoubleArray()
    is RealUncertainty -> flatten(result.values) + flatten(result.stdDev)
    is RealUncertaintyF32 -> flatten(result.values) + flatten(result.stdDev)
    is MellinUncertainty -> flatten(result.values) + flatten(result.covariance)
    is MellinUncertaintyF32 -> flatten(result.values) + flatten(result.covariance)
    else -> throw AssertionError("unknown result type ${result.javaClass}")
}

/** The C function names of the header, read when the test runs. */
private fun headerNames(): List<String> {
    val text = File(HEADER).readText()
    val names = Regex("""\b(rm_fftlog_[a-z0-9_]+)\s*\(""").findAll(text).map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty(), "the header $HEADER has no function name")
    return names.toList()
}

private fun wrapperText(): String =
    File(WRAPPER).walkTopDown().filter { it.isFile && it.name.endsWith(".kt") }.sortedBy { it.path }
        .joinToString("\n") { it.readText() }

/** Lines of kotlin/not-in-this-package.tsv: function, tab, reason. */
private fun notInPackage(): Map<String, String> {
    val file = File(MISSING)
    if (!file.isFile) return emptyMap()
    val result = linkedMapOf<String, String>()
    for (line in file.readLines()) {
        if (line.isBlank() || line.startsWith("#")) continue
        val parts = line.split("\t")
        check(parts.size == 2 && parts[1].isNotBlank(), "$MISSING: a line needs a function, a tab and a reason: $line")
        result[parts[0]] = parts[1]
    }
    return result
}

private fun coverage() {
    val names = headerNames()
    val text = wrapperText()
    val absent = notInPackage()
    val lacking = mutableListOf<String>()
    for (name in names) {
        if (name in absent) continue
        val marker = "`$name`"
        val start = text.indexOf(marker)
        if (start < 0) { lacking += name; continue }
        val end = text.indexOf("/**", start).let { if (it < 0) text.length else it }
        if (!Regex("""JavaFftlog\.\w+\(""").containsMatchIn(text.substring(start, end))) lacking += name
    }
    check(lacking.isEmpty(), "no Kotlin call and no line in $MISSING for: ${lacking.joinToString(", ")}")
    for (name in absent.keys) check(name in names, "$MISSING names a function that the header has not: $name")
    println("KOTLIN HEADER COVERAGE GREEN: ${names.size - absent.size} wrapped, ${absent.size} in $MISSING")
}

private fun fixtureRows(): List<List<String>> {
    val rows = File(FIXTURES).readLines()
    return rows.drop(2).filter { it.isNotBlank() }.map { it.split("\t") }
}

private fun doubleFixtures() {
    val counts = linkedMapOf<String, Int>()
    for (row in fixtureRows()) {
        val a = row[1].split(";")
        val scale = if (row[4].isEmpty()) 1.0 else row[4].toDouble()
        counts[row[0]] = (counts[row[0]] ?: 0) + 1
        val got: DoubleArray
        when (row[0]) {
            "ln_gamma" -> got = flatten(Fftlog.lnGamma(Complex(a[0].toDouble(), a[1].toDouble())))
            "low_ringing_offset" ->
                got = flatten(Fftlog.lowRingingOffset(a[0].toDouble(), a[1].toDouble(), a[2].toDouble(), a[3].toDouble()))
            "coefficients" -> got = flatten(Fftlog.coefficients(
                mu = a[0].toDouble(), bias = a[1].toDouble(), n = a[2].toLong(), dln = a[3].toDouble(), offset = a[4].toDouble()))
            "fht" -> got = Fftlog.fht(numbers(a[4]), mu = a[0].toDouble(), dln = a[2].toDouble(),
                offset = a[3].toDouble(), bias = a[1].toDouble())
            "gaussian_pair" -> {
                val dln = a[1].toDouble()
                val actual = Fftlog.fht(numbers(a[2]), mu = a[0].toDouble(), dln = dln)
                var x = -127.5 * dln
                val selected = ArrayList<Double>()
                for (value in actual) {
                    val k = exp(x)
                    x += dln
                    if (k > 0.1 && k < 5.0) selected.add(value)
                }
                near(selected.toDoubleArray(), numbers(row[3]), (1.6e-6 + 8 * 1.0.ulp) * scale, "Gaussian analytic pair")
                continue
            }
            else -> throw AssertionError("unknown fixture ${row[0]}")
        }
        near(got, numbers(row[3]), 512 * 1.0.ulp * scale, row[0])
    }
    check(counts.isNotEmpty(), "no fixture row")
    println("KOTLIN DOUBLE FIXTURES GREEN: $counts")
}

private fun floatFixtures() {
    var count = 0
    val ulp = 1.0f.ulp.toDouble()
    for (row in fixtureRows()) {
        val a = row[1].split(";")
        val scale = row[4].toDouble()
        val want = numbers(row[3])
        var tolerance = 128 * ulp * scale
        val got: DoubleArray
        when (row[0]) {
            "ln_gamma" -> {
                got = flatten(Fftlog.lnGamma(ComplexF32(a[0].toFloat(), a[1].toFloat())))
                tolerance = 64 * ulp * scale
            }
            "low_ringing_offset" ->
                got = flatten(Fftlog.lowRingingOffset(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
            "coefficients" -> got = flatten(Fftlog.coefficients(
                mu = a[0].toFloat(), bias = a[1].toFloat(), n = a[2].toLong(), dln = a[3].toFloat(), offset = a[4].toFloat()))
            "fht" -> {
                got = flatten(Fftlog.fht(floats(a[4]), mu = a[0].toFloat(), dln = a[2].toFloat(),
                    offset = a[3].toFloat(), bias = a[1].toFloat()))
                tolerance = 512 * ulp * scale
            }
            "gaussian_pair" -> {
                val dln = a[1].toDouble()
                val transformed = Fftlog.fht(floats(a[2]), mu = a[0].toFloat(), dln = a[1].toFloat())
                var x = -127.5 * dln
                val selected = ArrayList<Double>()
                for (value in transformed) {
                    val k = exp(x)
                    x += dln
                    if (k > 0.1 && k < 5.0) selected.add(value.toDouble())
                }
                got = selected.toDoubleArray()
                tolerance = (1.6e-6 + 8 * ulp) * scale
            }
            else -> throw AssertionError(row[0])
        }
        near(got, want, tolerance, row[0] + " f32")
        count++
    }
    check(count > 0, "no fixture row")
    println("KOTLIN FLOAT FIXTURES GREEN: $count rows")
}

private val oracle: Map<String, () -> Any> = with(Fftlog) {
    mapOf(
        "ln_gamma" to { lnGamma(Complex(1.0, 0.0)) },
        "reciprocal_center" to { reciprocalCenter(1.0, 0.0) },
        "low_ringing_offset" to { lowRingingOffset(0.0, 0.0, 0.25, 0.0) },
        "fht_scratch_len" to { fhtScratchLen(4) },
        "new" to { newComplex(3.0, 4.0) },
        "from_f64" to { fromF64(1.0) },
        "to_f64" to { toF64(1.0) },
        "is_finite" to { isFinite(1.0) },
        "ln" to { ln(1.0) },
        "atan2" to { atan2(1.0, 1.0) },
        "hypot" to { hypot(1.0, 4.0) },
        "log_grid" to { logGrid(1.0, 0.25, 4) },
        "coefficients" to { coefficients(0.0, 0.0, 4, 0.25, 0.0) },
        "fht" to { fht(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0.0, 0.25, 0.0, 0.0) },
        "ifht" to { ifht(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0.0, 0.25, 0.0, 0.0) },
        "ln_gamma_f32" to { lnGamma(ComplexF32(1.0f, 0.0f)) },
        "reciprocal_center_f32" to { reciprocalCenter(1.0f, 0.0f) },
        "low_ringing_offset_f32" to { lowRingingOffset(0.0f, 0.0f, 0.25f, 0.0f) },
        "fht_scratch_len_f32" to { fhtScratchLenF32(4) },
        "new_f32" to { newComplex(3.0f, 4.0f) },
        "from_f64_f32" to { fromF64F32(1.0) },
        "to_f64_f32" to { toF64(1.0f) },
        "is_finite_f32" to { isFinite(1.0f) },
        "ln_f32" to { ln(1.0f) },
        "atan2_f32" to { atan2(1.0f, 1.0f) },
        "hypot_f32" to { hypot(1.0f, 4.0f) },
        "log_grid_f32" to { logGrid(1.0f, 0.25f, 4) },
        "coefficients_f32" to { coefficients(0.0f, 0.0f, 4, 0.25f, 0.0f) },
        "fht_f32" to { fht(floatArrayOf(1f, 2f, 3f, 4f), 0.0f, 0.25f, 0.0f, 0.0f) },
        "ifht_f32" to { ifht(floatArrayOf(1f, 2f, 3f, 4f), 0.0f, 0.25f, 0.0f, 0.0f) },
        "spherical_bessel" to { sphericalBessel(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0.0, 0.25, 0.0, 0.0) },
        "ispherical_bessel" to { isphericalBessel(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0.0, 0.25, 0.0, 0.0) },
        "spherical_bessel_f32" to { sphericalBessel(floatArrayOf(1f, 2f, 3f, 4f), 0.0f, 0.25f, 0.0f, 0.0f) },
        "ispherical_bessel_f32" to { isphericalBessel(floatArrayOf(1f, 2f, 3f, 4f), 0.0f, 0.25f, 0.0f, 0.0f) },
        "mellin_scratch_len" to { mellinScratchLen(4) },
        "fht_u_scratch_len" to { fhtUScratchLen(4) },
        "fht_u" to { fhtU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1.0), 0.0, 0.25, 0.0, 0.0) },
        "ifht_u" to { ifhtU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1.0), 0.0, 0.25, 0.0, 0.0) },
        "spherical_bessel_u" to { sphericalBesselU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1.0), 0.0, 0.25, 0.0, 0.0) },
        "ispherical_bessel_u" to { isphericalBesselU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1.0), 0.0, 0.25, 0.0, 0.0) },
        "mellin" to { mellin(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0.25, 0.0) },
        "mellin_u" to { mellinU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1.0), 0.25, 0.0) },
        "inverse_mellin" to { inverseMellin(arrayOf(Complex(1.0, 0.0), Complex(1.0, 0.0), Complex(1.0, 0.0), Complex(1.0, 0.0)), 0.25, 0.0) },
        "amplitude_phase_std" to { amplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0) },
        "mellin_scratch_len_f32" to { mellinScratchLenF32(4) },
        "fht_u_scratch_len_f32" to { fhtUScratchLenF32(4) },
        "fht_u_f32" to { fhtU(floatArrayOf(1f, 2f, 3f, 4f), floatArrayOf(0.1ff), 0.0f, 0.25f, 0.0f, 0.0f) },
        "ifht_u_f32" to { ifhtU(floatArrayOf(1f, 2f, 3f, 4f), floatArrayOf(0.1ff), 0.0f, 0.25f, 0.0f, 0.0f) },
        "spherical_bessel_u_f32" to { sphericalBesselU(floatArrayOf(1f, 2f, 3f, 4f), floatArrayOf(0.1ff), 0.0f, 0.25f, 0.0f, 0.0f) },
        "ispherical_bessel_u_f32" to { isphericalBesselU(floatArrayOf(1f, 2f, 3f, 4f), floatArrayOf(0.1ff), 0.0f, 0.25f, 0.0f, 0.0f) },
        "mellin_f32" to { mellin(floatArrayOf(1f, 2f, 3f, 4f), 0.25f, 0.0f) },
        "mellin_u_f32" to { mellinU(floatArrayOf(1f, 2f, 3f, 4f), floatArrayOf(0.1ff), 0.25f, 0.0f) },
        "inverse_mellin_f32" to { inverseMellin(arrayOf(ComplexF32(1f, 0f), ComplexF32(1f, 0f), ComplexF32(1f, 0f), ComplexF32(1f, 0f)), 0.25f, 0.0f) },
        "amplitude_phase_std_f32" to { amplitudePhaseStd(3.0f, 4.0f, 0.01f, 0.01f, 0.0f) },
        "hankel_ogata_nodes" to { hankelOgataNodes(0, 1.0, 4, 0.05) },
        "hankel_ogata" to { hankelOgata(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 0, 1.0, 4, 0.05) }
    )
}

/** Compare each function with the direct C call; the C result file comes from the gate. */
private fun oracleReplay() {
    val path = System.getProperty("ricemath.kotlin.oracle") ?: throw AssertionError("property ricemath.kotlin.oracle is not set")
    val rows = File(path).readLines().filter { it.isNotBlank() }.associate { line ->
        val parts = line.split(" ")
        parts[0] to DoubleArray(parts.size - 1) { parts[it + 1].toDouble() }
    }
    check(rows.isNotEmpty(), "the C result file $path has no row")
    var compared = 0
    for ((name, call) in oracle) {
        val want = rows[name]
        if (want == null) {
            println("NO REPLAY DATA: $name: the C result file has no row for it")
            continue
        }
        near(flatten(call()), want, 0.0, name)
        compared++
    }
    for (name in rows.keys) check(name in oracle, "the C result file has a row that no Kotlin call replays: $name")
    for (name in headerNames()) {
        val short = name.removePrefix("rm_fftlog_")
        if (short !in oracle && short !in notInPackage().keys.map { it.removePrefix("rm_fftlog_") }) {
            println("NO REPLAY DATA: $name: no replay row in this test yet")
        }
    }
    check(compared > 0, "no C result row was compared")
    println("KOTLIN C REPLAY GREEN: $compared functions")
}

private fun replay() {
    doubleFixtures()
    floatFixtures()
    oracleReplay()
}

private fun errors() {
    try {
        Fftlog.logGrid(center = -1.0, dln = 0.5, n = 4)
        throw AssertionError("missing invalid error")
    } catch (error: FftlogException) {
        check(error.kind == com.ricemath.fftlog.FftlogException.Kind.INVALID && error.argument == "center" &&
            error.reason == "must be finite and positive" && error.message!!.contains("INVALID"), "C detail fields")
    }
    try {
        Fftlog.fhtU(doubleArrayOf(1.0, 2.0), doubleArrayOf(0.1, 0.1, 0.1), mu = 0.0, dln = 0.25)
        throw AssertionError("missing length error")
    } catch (error: FftlogException) {
        check(error.kind == com.ricemath.fftlog.FftlogException.Kind.LENGTH && error.reason.isNotEmpty(), "length fields")
    }
    try {
        Fftlog.fhtScratchLen(Long.MAX_VALUE)
        throw AssertionError("missing overflow")
    } catch (error: FftlogException) {
        check(error.kind == com.ricemath.fftlog.FftlogException.Kind.OVERFLOW, "overflow kind")
    }
    check(Fftlog.hypot(3.0, 4.0) == 5.0, "the process survives C errors")
    val sentinel = IllegalStateException("callback sentinel")
    var calls = 0
    try {
        Fftlog.hankelOgata({ _ -> calls++; throw sentinel }, nu = 0, k = 1.0, n = 8, h = 0.05)
        throw AssertionError("callback exception lost")
    } catch (error: IllegalStateException) {
        check(error === sentinel && calls == 1, "the callback stops and its exception stays")
    }
    val integral = Fftlog.hankelOgata({ x -> exp(-x * x / 2) }, nu = 0, k = 1.0, n = 2000, h = 0.005)
    check(abs(integral[0] - exp(-0.5)) < 1e-6, "Ogata callback analytic pair")
    val withError = Fftlog.fhtU(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(0.1, 0.1, 0.1, 0.1), mu = 0.0, dln = 0.25)
    check(withError.values.size == 4 && withError.stdDev.size == 4, "result field names")
    println("KOTLIN ERRORS AND CALLBACK GREEN")
}

private fun block(page: String, tag: String): String {
    val start = "```$tag\n"
    val position = page.indexOf(start)
    check(position >= 0, "the page has no block $tag")
    return page.substring(position + start.length, page.indexOf("```", position + start.length))
}

private fun run(command: List<String>, output: File?) {
    val builder = ProcessBuilder(command)
    if (output != null) builder.redirectOutput(output) else builder.inheritIO()
    builder.redirectError(ProcessBuilder.Redirect.INHERIT)
    val process = builder.start()
    if (!process.waitFor(180, TimeUnit.SECONDS)) {
        process.destroyForcibly()
        throw AssertionError("timeout: $command")
    }
    check(process.exitValue() == 0, "failed: $command")
}

private fun page() {
    val text = File(PAGE).readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    for (part in listOf("<!-- user-page -->", "## Install", "## Example", "Output:", "## How to read an error",
        "## Functions", "## Release notes")) check(text.contains(part), "the page has no $part")
    val absent = notInPackage()
    for (name in headerNames()) {
        if (name in absent) check(text.contains("Unavailable: `$name`"), "the page does not name $name as unavailable")
        else check(text.contains("`$name`"), "the page has no line for $name")
    }
    val kotlinc = System.getProperty("ricemath.kotlin.kotlinc") ?: throw AssertionError("property ricemath.kotlin.kotlinc is not set")
    val classpath = System.getProperty("ricemath.kotlin.classpath") ?: throw AssertionError("property ricemath.kotlin.classpath is not set")
    val library = System.getProperty("ricemath.fftlog.lib") ?: throw AssertionError("property ricemath.fftlog.lib is not set")
    val directory = File("target/kotlin/page").absoluteFile
    directory.deleteRecursively()
    directory.mkdirs()
    File(directory, "Example.kt").writeText(block(text, "kotlin"))
    run(listOf(kotlinc, "-Werror", "-jvm-target", "22", "-cp", classpath, "-d", File(directory, "classes").path,
        File(directory, "Example.kt").path), null)
    val output = File(directory, "output.txt")
    val java = File(System.getProperty("java.home"), "bin/java").path
    run(listOf(java, "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED", "-Dricemath.fftlog.lib=$library",
        "-cp", File(directory, "classes").path + File.pathSeparator + classpath, "ExampleKt"), output)
    check(output.readText().replace("\r\n", "\n") == block(text, "text"), "the documented output differs from the example output")
    println("KOTLIN USER PAGE EXAMPLE GREEN")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test: $name (use coverage, replay, errors or page)")
    }
}
