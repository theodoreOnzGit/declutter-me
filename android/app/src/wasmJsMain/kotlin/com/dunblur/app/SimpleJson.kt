package com.dunblur.app

internal sealed interface JsonVal {
    data class Obj(val fields: Map<String, JsonVal>) : JsonVal
    data class Arr(val items: List<JsonVal>) : JsonVal
    data class Str(val value: String) : JsonVal
    data class Num(val raw: String) : JsonVal
    data class Bool(val value: Boolean) : JsonVal
    data object Null : JsonVal

    fun asObj(): Obj? = this as? Obj
    fun asArr(): List<JsonVal> = (this as? Arr)?.items ?: emptyList()
    fun asStr(): String? = (this as? Str)?.value
    fun asLong(): Long? = (this as? Num)?.raw?.toDoubleOrNull()?.toLong()
    fun asInt(): Int? = (this as? Num)?.raw?.toDoubleOrNull()?.toInt()
    fun asFloat(): Float? = (this as? Num)?.raw?.toFloatOrNull()
    fun asBool(): Boolean? = (this as? Bool)?.value

    operator fun get(key: String): JsonVal? = (this as? Obj)?.fields?.get(key)
}

internal fun JsonVal.str(key: String): String? = get(key)?.asStr()
internal fun JsonVal.long(key: String): Long? = get(key)?.asLong()
internal fun JsonVal.int(key: String): Int? = get(key)?.asInt()
internal fun JsonVal.float(key: String): Float? = get(key)?.asFloat()
internal fun JsonVal.bool(key: String): Boolean? = get(key)?.asBool()
internal fun JsonVal.arr(key: String): List<JsonVal> = get(key)?.asArr() ?: emptyList()

internal fun jsonString(s: String): String {
    val sb = StringBuilder(s.length + 2)
    sb.append('"')
    for (ch in s) {
        when (ch) {
            '"' -> sb.append("\\\"")
            '\\' -> sb.append("\\\\")
            '\b' -> sb.append("\\b")
            '\u000C' -> sb.append("\\f")
            '\n' -> sb.append("\\n")
            '\r' -> sb.append("\\r")
            '\t' -> sb.append("\\t")
            else -> {
                if (ch.code < 0x20) {
                    val hex = ch.code.toString(16).padStart(4, '0')
                    sb.append("\\u").append(hex)
                } else {
                    sb.append(ch)
                }
            }
        }
    }
    sb.append('"')
    return sb.toString()
}

internal fun jsonValue(v: Any?): String = when (v) {
    null -> "null"
    is Boolean -> if (v) "true" else "false"
    is Int, is Long, is Float, is Double -> v.toString()
    is String -> jsonString(v)
    is List<*> -> v.joinToString(",", "[", "]") { jsonValue(it) }
    is Map<*, *> -> v.entries.joinToString(",", "{", "}") { (k, mv) ->
        "${jsonString(k.toString())}:${jsonValue(mv)}"
    }
    else -> jsonString(v.toString())
}

internal fun jsonObject(vararg pairs: Pair<String, Any?>): String =
    pairs.joinToString(",", "{", "}") { (k, v) -> "${jsonString(k)}:${jsonValue(v)}" }

internal fun parseJson(input: String): JsonVal = JsonParser(input).parse()

private class JsonParser(private val s: String) {
    private var i = 0

    fun parse(): JsonVal {
        skipWs()
        val v = readValue()
        skipWs()
        return v
    }

    private fun skipWs() {
        while (i < s.length && s[i] in " \t\r\n") i++
    }

    private fun readValue(): JsonVal {
        skipWs()
        if (i >= s.length) error("Unexpected end of JSON")
        return when (s[i]) {
            '{' -> readObject()
            '[' -> readArray()
            '"' -> JsonVal.Str(readString())
            't' -> { expect("true"); JsonVal.Bool(true) }
            'f' -> { expect("false"); JsonVal.Bool(false) }
            'n' -> { expect("null"); JsonVal.Null }
            else -> readNumber()
        }
    }

    private fun expect(lit: String) {
        if (!s.startsWith(lit, i)) error("Expected $lit at $i")
        i += lit.length
    }

    private fun readObject(): JsonVal.Obj {
        i++ // {
        val map = linkedMapOf<String, JsonVal>()
        skipWs()
        if (i < s.length && s[i] == '}') {
            i++
            return JsonVal.Obj(map)
        }
        while (i < s.length) {
            skipWs()
            val key = readString()
            skipWs()
            if (i >= s.length || s[i] != ':') error("Expected ':' at $i")
            i++
            val value = readValue()
            map[key] = value
            skipWs()
            if (i < s.length && s[i] == ',') {
                i++
                continue
            }
            if (i < s.length && s[i] == '}') {
                i++
                return JsonVal.Obj(map)
            }
            error("Malformed JSON object at $i")
        }
        error("Unterminated JSON object")
    }

    private fun readArray(): JsonVal.Arr {
        i++ // [
        val list = mutableListOf<JsonVal>()
        skipWs()
        if (i < s.length && s[i] == ']') {
            i++
            return JsonVal.Arr(list)
        }
        while (i < s.length) {
            list.add(readValue())
            skipWs()
            if (i < s.length && s[i] == ',') {
                i++
                continue
            }
            if (i < s.length && s[i] == ']') {
                i++
                return JsonVal.Arr(list)
            }
            error("Malformed JSON array at $i")
        }
        error("Unterminated JSON array")
    }

    private fun readString(): String {
        if (i >= s.length || s[i] != '"') error("Expected string at $i")
        i++ // opening "
        val sb = StringBuilder()
        while (i < s.length) {
            val ch = s[i++]
            when (ch) {
                '"' -> return sb.toString()
                '\\' -> {
                    if (i >= s.length) error("Unterminated escape")
                    when (val esc = s[i++]) {
                        '"', '\\', '/' -> sb.append(esc)
                        'b' -> sb.append('\b')
                        'f' -> sb.append('\u000C')
                        'n' -> sb.append('\n')
                        'r' -> sb.append('\r')
                        't' -> sb.append('\t')
                        'u' -> {
                            val hex = s.substring(i, (i + 4).coerceAtMost(s.length))
                            i += 4
                            sb.append(hex.toInt(16).toChar())
                        }
                        else -> sb.append(esc)
                    }
                }
                else -> sb.append(ch)
            }
        }
        error("Unterminated string")
    }

    private fun readNumber(): JsonVal.Num {
        val start = i
        while (i < s.length && s[i] !in ",}] \t\r\n") i++
        return JsonVal.Num(s.substring(start, i))
    }
}
