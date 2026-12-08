package salvo.main

data class FileHandle(
    val name: String,
)

object __Codec_FileHandle_ : salvo.WireCodec<FileHandle> {
    override fun enc(v: FileHandle, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
    }
    override fun dec(inp: salvo.WireIn): FileHandle = FileHandle(salvo.StrCodec.dec(inp))
}

fun openFile(console_: salvo.std.core.console.Console, name: String): FileHandle {
    salvo.std.core.console.println__Str_(console_, "1. open ${name}")
    return FileHandle(name = name)
}

fun close(console_: salvo.std.core.console.Console, handle: FileHandle) {
    salvo.std.core.console.println__Str_(console_, "1. close ${handle.name}")
}

fun readSize(console_: salvo.std.core.console.Console, name: String, want: Int): Int {
    val thereIs: Int = salvo.std.core.string.sizePlatform_(name)
    val handle: FileHandle = salvo.main.openFile(console_, name)
    if ((want > thereIs)) {
        salvo.std.core.console.println__Str_(console_, "1. asked for more than there is")
        salvo.main.close(console_, handle)
        return thereIs
    }
    salvo.main.close(console_, handle)
    return want
}

fun parsePort(text: String): Int {
    val n: Int? = salvo.std.core.string.parseIntPlatform_(text)
    if ((n == null)) {
        throw salvo.ThrowSignal("not a number: ${text}", "Str")
    }
    val n__1_: Int = n!!
    if ((n__1_ < 1)) {
        throw salvo.ThrowSignal("port must be positive", "Str")
    }
    val n__2_: Int = n!!
    return n__2_
}

fun portOf(config: String): Int {
    val port: Int = salvo.main.parsePort(config)
    return (port * 1)
}

fun portFromFile(console_: salvo.std.core.console.Console, name: String, text: String): Int {
    val handle: FileHandle = salvo.main.openFile(console_, name)
    val from: String = handle.name
    salvo.main.close(console_, handle)
    salvo.std.core.console.println__Str_(console_, "2. reading a port out of ${from}")
    return salvo.main.parsePort(text)
}

fun strictPort(text: String): Int {
    if ((salvo.std.core.string.sizePlatform_(text) == 0)) {
        throw salvo.ThrowSignal("empty", "Str")
    }
    val n: Int? = salvo.std.core.string.parseIntPlatform_(text)
    if ((n == null)) {
        throw salvo.ThrowSignal(salvo.std.core.string.sizePlatform_(text), "Int")
    }
    val n__1_: Int = n!!
    return n__1_
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun report(console_: salvo.std.core.console.Console, label: String, config: String) {
    val outcome: salvo.std.core.result.Result<Int, String> = try {
        salvo.std.core.result.Result.Ok<Int, String>(salvo.main.portOf(config))
    } catch (__signal_: salvo.ThrowSignal) {
        salvo.std.core.result.Result.Err<Int, String>(__signal_.payload as String)
    }
    when {
        (outcome is salvo.std.core.result.Result.Ok<*, *>) -> {
            val outcome__1_: Int = ((outcome as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.println__Str_(console_, "3. ${label}: port ${outcome__1_}")
        }
        (outcome is salvo.std.core.result.Result.Err<*, *>) -> {
            val outcome__2_: String = ((outcome as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "3. ${label}: rejected — ${outcome__2_}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:115:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val small: Int = salvo.main.readSize(__handle__2_, "notes.txt", 3)
    salvo.std.core.console.println__Str_(__handle__2_, "1. read ${small}")
    val clamped: Int = salvo.main.readSize(__handle__2_, "notes.txt", 99)
    salvo.std.core.console.println__Str_(__handle__2_, "1. read ${clamped}")
    salvo.main.report(__handle__2_, "good", "8080")
    salvo.main.report(__handle__2_, "bad", "http")
    val guarded: salvo.std.core.result.Result<Int, String> = try {
        salvo.std.core.result.Result.Ok<Int, String>(salvo.main.portFromFile(__handle__2_, "ports.txt", "-1"))
    } catch (__signal_: salvo.ThrowSignal) {
        salvo.std.core.result.Result.Err<Int, String>(__signal_.payload as String)
    }
    when {
        (guarded is salvo.std.core.result.Result.Ok<*, *>) -> {
            val guarded__3_: Int = ((guarded as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.println__Str_(__handle__2_, "3. guarded: ${guarded__3_}")
        }
        (guarded is salvo.std.core.result.Result.Err<*, *>) -> {
            val guarded__4_: String = ((guarded as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.println__Str_(__handle__2_, "3. guarded: rejected — ${guarded__4_}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:142:5"))
        }
    }
    val mixed: salvo.std.core.result.Result<Int, StrOrInt> = try {
        salvo.std.core.result.Result.Ok<Int, StrOrInt>(salvo.main.strictPort(""))
    } catch (__signal_: salvo.ThrowSignal) {
        when (__signal_.tag) {
            "Str" -> salvo.std.core.result.Result.Err<Int, StrOrInt>(StrOrInt.Str(__signal_.payload as String))
            "Int" -> salvo.std.core.result.Result.Err<Int, StrOrInt>(StrOrInt.Int(__signal_.payload as Int))
            "Str | Int" -> salvo.std.core.result.Result.Err<Int, StrOrInt>(__signal_.payload as StrOrInt)
            else -> throw __signal_
        }
    }
    when {
        (mixed is salvo.std.core.result.Result.Ok<*, *>) -> {
            val mixed__5_: Int = ((mixed as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.println__Str_(__handle__2_, "3. mixed: ${mixed__5_}")
        }
        (mixed is salvo.std.core.result.Result.Err<*, *>) -> {
            val mixed__6_: StrOrInt = ((mixed as salvo.std.core.result.Result.Err<*, *>).value as StrOrInt)
            val why: StrOrInt = mixed__6_
            when {
                (why is StrOrInt.Str) -> {
                    val why__7_: String = ((why as StrOrInt.Str).value as String)
                    salvo.std.core.console.println__Str_(__handle__2_, "3. mixed: message ${why__7_}")
                }
                (why is StrOrInt.Int) -> {
                    val why__8_: Int = ((why as StrOrInt.Int).value as Int)
                    salvo.std.core.console.println__Str_(__handle__2_, "3. mixed: length ${why__8_}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:162:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:156:5"))
        }
    }
    val outer: salvo.std.core.result.Result<Int, String> = try {
        val inner: salvo.std.core.result.Result<Int, String> = try {
            salvo.std.core.result.Result.Ok<Int, String>(salvo.main.parsePort("nope"))
        } catch (__signal_: salvo.ThrowSignal) {
            salvo.std.core.result.Result.Err<Int, String>(__signal_.payload as String)
        }
        salvo.std.core.result.Result.Ok<Int, String>(when {
            (inner is salvo.std.core.result.Result.Ok<*, *>) -> {
                val inner__9_: Int = ((inner as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                val got: Int = inner__9_
                got
            }
            (inner is salvo.std.core.result.Result.Err<*, *>) -> {
                val inner__10_: String = ((inner as salvo.std.core.result.Result.Err<*, *>).value as String)
                salvo.std.core.console.println__Str_(__handle__2_, "3. inner caught: ${inner__10_}")
                salvo.main.parsePort("also nope")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:179:9"))
            }
        })
    } catch (__signal_: salvo.ThrowSignal) {
        salvo.std.core.result.Result.Err<Int, String>(__signal_.payload as String)
    }
    when {
        (outer is salvo.std.core.result.Result.Ok<*, *>) -> {
            val outer__11_: Int = ((outer as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.println__Str_(__handle__2_, "3. outer: ${outer__11_}")
        }
        (outer is salvo.std.core.result.Result.Err<*, *>) -> {
            val outer__12_: String = ((outer as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.println__Str_(__handle__2_, "3. outer caught: ${outer__12_}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:190:5"))
        }
    }
}


sealed interface StrOrInt {
    val value: Any?
    data class Str(override val value: kotlin.String) : StrOrInt
    data class Int(override val value: kotlin.Int) : StrOrInt
}

