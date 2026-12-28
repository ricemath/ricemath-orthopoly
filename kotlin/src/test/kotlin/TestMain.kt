import com.ricemath.orthopoly.kotlin.ErrorKind
import com.ricemath.orthopoly.kotlin.Family
import com.ricemath.orthopoly.kotlin.Measured
import com.ricemath.orthopoly.kotlin.Orthopoly
import com.ricemath.orthopoly.kotlin.OrthopolyException
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.util.Locale

// Tests of the Kotlin package. Run: TestMainKt <coverage|replay|errors|page> <arguments>.
// A test that finds a fault throws an exception, so the process ends with a code that is not 0.

private val WRAPPER: Class<*> = Class.forName("com.ricemath.orthopoly.kotlin.Orthopoly")
private const val PREPARATION_LINE = "<!-- package: in preparation -->"

private fun fail(message: String): Nothing = throw IllegalStateException(message)

private fun camel(name: String): String {
    val sb = StringBuilder()
    var up = false
    for (c in name) {
        if (c == '_') {
            up = true
        } else {
            sb.append(if (up) c.uppercaseChar() else c)
            up = false
        }
    }
    return sb.toString()
}

private fun wrapperNames(): Set<String> =
    WRAPPER.methods.filter { it.declaringClass == WRAPPER && !it.name.contains('$') }
        .map { it.name }.toSortedSet()

// ---- coverage ----

private fun readTsv(path: String): Map<String, String> {
    val out = LinkedHashMap<String, String>()
    for (line in File(path).readLines()) {
        if (line.isBlank() || line.startsWith("#")) continue
        val parts = line.split("\t")
        if (parts.size != 2 || parts[1].isBlank()) fail("bad line in $path: $line")
        out[parts[0]] = parts[1]
    }
    return out
}

private fun declaredFunctions(includeDir: String): Map<String, Boolean> {
    val out = LinkedHashMap<String, Boolean>()
    val headers = File(includeDir).listFiles { f -> f.name.matches(Regex("ricemath_orthopoly.*\\.h")) }
        ?: fail("no header folder $includeDir")
    for (h in headers.sortedBy { it.name }) {
        for (m in Regex("rm_orthopoly_([a-z0-9_]+)\\(").findAll(h.readText())) {
            out.putIfAbsent(m.groupValues[1], h.name.endsWith("_measured.h"))
        }
    }
    return out
}

private fun hasWrapper(c: String, measured: Boolean, lines: List<String>): Boolean {
    val name = if (measured) c.removeSuffix("_u") else c
    val single = name.endsWith("_f32")
    val kotlinName = camel(if (single) name.removeSuffix("_f32") else name)
    val declaration = Regex("fun (\\w+)\\(")
    return lines.any { line ->
        val found = declaration.find(line)?.groupValues?.get(1)
        val isFloat = line.contains("Float") || (found?.endsWith("F32") ?: false)
        found != null && (found == kotlinName || (single && found == kotlinName + "F32")) &&
            isFloat == single && line.contains("Measured") == measured
    }
}

private fun coverage(includeDir: String, wrapperDir: String, tsvPath: String) {
    val declared = declaredFunctions(includeDir)
    val listed = readTsv(tsvPath)
    val lines = File(wrapperDir).listFiles { f -> f.name.endsWith(".kt") }!!
        .sortedBy { it.name }.flatMap { it.readLines() }
    val missing = ArrayList<String>()
    for ((c, measured) in declared) {
        if (!hasWrapper(c, measured, lines) && !listed.containsKey("rm_orthopoly_$c")) missing.add(c)
    }
    val unknown = listed.keys.filter { !declared.containsKey(it.removePrefix("rm_orthopoly_")) }
    println("coverage: ${declared.size} functions, ${missing.size} missing $missing, " +
        "${listed.size} listed in the tsv file, ${unknown.size} unknown there $unknown")
    if (declared.isEmpty()) fail("coverage: no function found in the headers of $includeDir")
    if (missing.isNotEmpty()) fail("coverage: no wrapper and no tsv line for $missing")
    if (unknown.isNotEmpty()) fail("coverage: the tsv file names no header function: $unknown")
}

// ---- replay ----

private fun d(hex: String): Double =
    if (hex == "nan") Double.NaN
    else java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(hex, 16))

private fun f(hex: String): Float =
    if (hex == "nan") Float.NaN else java.lang.Float.intBitsToFloat(java.lang.Long.parseLong(hex, 16).toInt())

private fun floats(parts: List<String>): FloatArray = FloatArray(parts.size) { f(parts[it]) }

private fun doubles(parts: List<String>): DoubleArray = DoubleArray(parts.size) { d(parts[it]) }

private fun arguments(text: String, single: Boolean): List<Any> {
    val args = ArrayList<Any>()
    for (token in text.split(" ")) {
        val body = token.substring(1)
        when (token[0]) {
            'i' -> args.add(body.toLong())
            'x' -> args.add(if (single) f(body) else d(body))
            'a' -> {
                val parts = if (body.isEmpty()) emptyList() else body.split(",")
                args.add(if (single) floats(parts) else doubles(parts))
            }
            else -> {
                val parts = body.split(":")
                args.add(Family.valueOf(parts[0].uppercase(Locale.ROOT)))
                for (i in 1..2) {
                    val h = parts.getOrNull(i)
                    args.add(if (single) (if (h == null) 0f else f(h)) else (if (h == null) 0.0 else d(h)))
                }
            }
        }
    }
    return args
}

private fun fits(type: Class<*>, arg: Any): Boolean = when (type) {
    java.lang.Long.TYPE, Integer.TYPE -> arg is Long
    java.lang.Double.TYPE -> arg is Double
    java.lang.Float.TYPE -> arg is Float
    else -> type.isInstance(arg)
}

private fun find(name: String, args: List<Any>, single: Boolean): Method? {
    for (m in WRAPPER.methods) {
        if (m.declaringClass != WRAPPER || m.parameterCount != args.size) continue
        if (!(m.name == name || (single && m.name == name + "F32"))) continue
        val r = m.returnType
        val floatResult = r == java.lang.Float.TYPE || r == FloatArray::class.java ||
            r.simpleName.endsWith("F32")
        if (r != Void.TYPE && r != java.lang.Boolean.TYPE && floatResult != single) continue
        if (args.indices.all { fits(m.parameterTypes[it], args[it]) }) return m
    }
    return null
}

private fun hex(v: Any): String = when (v) {
    is Double -> if (v.isNaN()) "nan" else String.format("%016x", java.lang.Double.doubleToRawLongBits(v))
    is Float -> if (v.isNaN()) "nan" else String.format("%08x", java.lang.Float.floatToRawIntBits(v))
    else -> v.toString()
}

private fun array(v: Any): String {
    val n = java.lang.reflect.Array.getLength(v)
    return "a" + (0 until n).joinToString(",") { hex(java.lang.reflect.Array.get(v, it)) }
}

private fun format(v: Any?): String {
    if (v == null) return ""
    if (v is Boolean) return if (v) "i1" else "i0"
    if (v.javaClass.isArray) return array(v)
    if (v.javaClass.isRecord) {
        return v.javaClass.recordComponents.joinToString(" ") {
            val x = it.accessor.invoke(v)!!
            if (x.javaClass.isArray) array(x) else "x" + hex(x)
        }
    }
    return "x" + hex(v)
}

private fun errorKind(status: String): ErrorKind {
    val method = ErrorKind::class.java.getDeclaredMethod("fromStatus", Integer.TYPE)
    method.isAccessible = true
    return method.invoke(null, status.toInt()) as ErrorKind
}

private fun call(m: Method, args: List<Any>): Any? {
    val values = args.toTypedArray()
    for (i in values.indices) {
        if (m.parameterTypes[i] == Integer.TYPE) values[i] = Math.toIntExact(values[i] as Long)
    }
    return m.invoke(null, *values)
}

private fun run(m: Method, args: List<Any>, fields: List<String>): String {
    return try {
        val got = format(call(m, args))
        if (fields[4] != "0") "no error" else got
    } catch (e: InvocationTargetException) {
        val cause = e.cause
        val got = if (cause is OrthopolyException) "error " + cause.kind() else cause.toString()
        if (fields[4] != "0" && got == "error " + errorKind(fields[4])) fields[5] else got
    }
}

private fun replay(path: String) {
    val bad = ArrayList<String>()
    val seen = HashSet<String>()
    var done = 0
    for (line in File(path).readLines()) {
        val fields = line.split("\t")
        if (fields[0] != "CALL") continue
        val single = fields[1] == "f32"
        val args = arguments(fields[3], single)
        val m = find(camel(fields[2]), args, single)
        if (m == null) {
            bad.add("no method for $line")
            continue
        }
        seen.add(m.name)
        val got = run(m, args, fields)
        if (got != fields[5]) bad.add("$line -> $got")
        done++
    }
    bad.take(8).forEach { println("MISMATCH $it") }
    val without = wrapperNames().filter { !seen.contains(it) && !seen.contains(it.removeSuffix("F32")) }
    println("no replay data (the transcript has no CALL row for the function): $without")
    println("replay: $done calls, ${bad.size} differ")
    if (bad.isNotEmpty() || done == 0) fail("replay: ${bad.size} differ, $done calls")
}

// ---- errors and results ----

private fun check(condition: Boolean, message: String) {
    if (!condition) fail("errors: $message")
}

private fun errors() {
    val limit = Orthopoly.maxOrder()
    val e = try {
        Orthopoly.legendreP(limit + 1, 0.5)
        null
    } catch (x: OrthopolyException) {
        x
    }
    check(e != null, "an order above the limit was accepted")
    check(e!!.kind() == ErrorKind.ORDER_TOO_LARGE, "kind is ${e.kind()}")
    check(e.field() == "n", "field is ${e.field()}")
    check(e.limit() == limit, "limit is ${e.limit()}")
    val bad = try {
        Measured(0.3, -1.0)
        null
    } catch (x: OrthopolyException) {
        x
    }
    check(bad != null && bad.kind() == ErrorKind.BAD_STD_DEV, "a negative standard deviation")
    val pair = Orthopoly.legendrePWithDerivative(2, 0.5)
    check(pair.value == Orthopoly.legendreP(2, 0.5) && pair.derivative == 1.5, "result fields")
    val plain = Orthopoly.legendreP(3, 0.3)
    val measured = Orthopoly.legendreP(3, Measured(0.3, 0.01))
    check(measured.value().toRawBits() == plain.toRawBits(), "measured value differs from plain")
    check(measured.stdDev() > 0.0, "no standard deviation")
    check(Orthopoly.legendreP(3, Measured.exact(0.3)).stdDev() == 0.0, "exact input has a deviation")
    val support = Orthopoly.familySupport(Family.LEGENDRE)
    check(support.lo == -1.0 && support.hi == 1.0, "default arguments")
    Orthopoly.familyCheck(Family.JACOBI, b = 0.5, a = 0.25)
    println("errors: ok")
}

// ---- page ----

private fun page(path: String) {
    val text = File(path).readText()
    check(!text.contains(PREPARATION_LINE), "the page still has the preparation line")
    for (heading in listOf("## Install", "## Example", "## Errors", "## Release notes")) {
        check(text.contains("\n$heading\n"), "the page has no section $heading")
    }
    val missing = wrapperNames().filter { !text.contains("| `$it` |") }
    println("page: ${wrapperNames().size} functions, ${missing.size} without a table line $missing")
    check(missing.isEmpty(), "functions without a table line: $missing")
}

fun main(args: Array<String>) {
    when (args.getOrNull(0)) {
        "coverage" -> coverage(args[1], args[2], args[3])
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page(args[1])
        else -> fail("usage: TestMainKt coverage|replay|errors|page <arguments>")
    }
}
