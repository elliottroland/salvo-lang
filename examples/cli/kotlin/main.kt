package salvo.main

data class Tool(
    val verbose: Boolean,
    val command: salvo.Union2<Serve, Fetch>?,
)

object __Codec_Tool_ : salvo.WireCodec<Tool> {
    override fun enc(v: Tool, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.verbose, out)
        salvo.OptCodec(salvo.Union2Codec(__Codec_Serve_, __Codec_Fetch_)).enc(v.command, out)
    }
    override fun dec(inp: salvo.WireIn): Tool = Tool(salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.Union2Codec(__Codec_Serve_, __Codec_Fetch_)).dec(inp))
}

data class Serve(
    val net: Net,
    val port: Int = 8080,
    val output: String = "text",
    val tls: Tls?,
    val files: List<String>,
)

object __Codec_Serve_ : salvo.WireCodec<Serve> {
    override fun enc(v: Serve, out: salvo.WireOut) {
        __Codec_Net_.enc(v.net, out)
        salvo.IntCodec.enc(v.port, out)
        salvo.StrCodec.enc(v.output, out)
        salvo.OptCodec(__Codec_Tls_).enc(v.tls, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.files, out)
    }
    override fun dec(inp: salvo.WireIn): Serve = Serve(__Codec_Net_.dec(inp), salvo.IntCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.OptCodec(__Codec_Tls_).dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp))
}

data class Net(
    val host: String = "127.0.0.1",
    val workers: Int?,
)

object __Codec_Net_ : salvo.WireCodec<Net> {
    override fun enc(v: Net, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.host, out)
        salvo.OptCodec(salvo.IntCodec).enc(v.workers, out)
    }
    override fun dec(inp: salvo.WireIn): Net = Net(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.IntCodec).dec(inp))
}

data class Tls(
    val cert: String,
    val key: String,
)

object __Codec_Tls_ : salvo.WireCodec<Tls> {
    override fun enc(v: Tls, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.cert, out)
        salvo.StrCodec.enc(v.key, out)
    }
    override fun dec(inp: salvo.WireIn): Tls = Tls(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Fetch(
    val source: salvo.Union3<FromUrl, FromFile, FromStdin>,
    val header: List<String>,
)

object __Codec_Fetch_ : salvo.WireCodec<Fetch> {
    override fun enc(v: Fetch, out: salvo.WireOut) {
        salvo.Union3Codec(__Codec_FromUrl_, __Codec_FromFile_, __Codec_FromStdin_).enc(v.source, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.header, out)
    }
    override fun dec(inp: salvo.WireIn): Fetch = Fetch(salvo.Union3Codec(__Codec_FromUrl_, __Codec_FromFile_, __Codec_FromStdin_).dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp))
}

data class FromUrl(
    val url: String,
    val timeout: Int = 30,
)

object __Codec_FromUrl_ : salvo.WireCodec<FromUrl> {
    override fun enc(v: FromUrl, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.url, out)
        salvo.IntCodec.enc(v.timeout, out)
    }
    override fun dec(inp: salvo.WireIn): FromUrl = FromUrl(salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp))
}

data class FromFile(
    val file: String,
)

object __Codec_FromFile_ : salvo.WireCodec<FromFile> {
    override fun enc(v: FromFile, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.file, out)
    }
    override fun dec(inp: salvo.WireIn): FromFile = FromFile(salvo.StrCodec.dec(inp))
}

class FromStdin

object __Codec_FromStdin_ : salvo.WireCodec<FromStdin> {
    override fun enc(v: FromStdin, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): FromStdin = FromStdin()
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(t: Tool): String {
    val c: salvo.Union2<Serve, Fetch>? = t.command
    return when {
        (c is salvo.Union2.U1<*, *>) -> {
            val c__1_: Serve = ((c as salvo.Union2.U1<*, *>).value as Serve)
            val tls: Tls? = c__1_.tls
            val secure: String = (if ((tls == null)) {
                "plain"
            } else {
                val tls__2_: Tls = tls!!
                "tls ${tls__2_.cert}"
            })
            return "serve ${salvo.std.core.string.joinPlatform_(c__1_.files, ",")} on ${c__1_.net.host}:${c__1_.port} as ${c__1_.output}, ${secure}, ${when {
                (c__1_.net.workers != null) -> {
                    val __narrowed__3_: Int = c__1_.net.workers!!
                    __narrowed__3_
                }
                else -> {
                    1
                }
            }} worker(s)"
        }
        (c is salvo.Union2.U2<*, *>) -> {
            val c__4_: Fetch = ((c as salvo.Union2.U2<*, *>).value as Fetch)
            val s: salvo.Union3<FromUrl, FromFile, FromStdin> = c__4_.source
            val from: String = when {
                (s is salvo.Union3.U1<*, *, *>) -> {
                    val s__5_: FromUrl = ((s as salvo.Union3.U1<*, *, *>).value as FromUrl)
                    "${s__5_.url} (timeout ${s__5_.timeout}s)"
                }
                (s is salvo.Union3.U2<*, *, *>) -> {
                    val s__6_: FromFile = ((s as salvo.Union3.U2<*, *, *>).value as FromFile)
                    "file ${s__6_.file}"
                }
                (s is salvo.Union3.U3<*, *, *>) -> {
                    val s__7_: FromStdin = ((s as salvo.Union3.U3<*, *, *>).value as FromStdin)
                    "standard input"
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:108:24"))
                }
            }
            return "fetch ${from} with ${salvo.std.core.list.sizePlatform_(c__4_.header)} header(s)"
        }
        (c == null) -> {
            return "nothing to do"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:96:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun show(console_: salvo.std.core.console.Console, line: List<String>) {
    salvo.std.core.console.println__Str_(console_, "\$ tool ${salvo.std.core.string.joinPlatform_(line, " ")}")
    val r: salvo.Union2<Tool, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.std.args.parseArgs(line, ::argSpec__SpecTool_, ::fromFound__Found_OkToolOrErrsNonEmptyListArgError_)
    when {
        (r is salvo.Union2.U1<*, *>) -> {
            val r__1_: Tool = ((r as salvo.Union2.U1<*, *>).value as Tool)
            val loud: String = (if (r__1_.verbose) {
                " (verbose)"
            } else {
                ""
            })
            salvo.std.core.console.println__Str_(console_, "  ${salvo.main.describe(r__1_)}${loud}")
        }
        (r is salvo.Union2.U2<*, *>) -> {
            val r__2_: List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = ((r as salvo.Union2.U2<*, *>).value as List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>)
            for (e in salvo.platform.std.core.list.each(r__2_)) {
                val one: salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested> = e
                if ((one is salvo.Union11.U11<*, *, *, *, *, *, *, *, *, *, *>)) {
                    val one__3_: salvo.std.args.HelpRequested = ((one as salvo.Union11.U11<*, *, *, *, *, *, *, *, *, *, *>).value as salvo.std.args.HelpRequested)
                    console_.print(one__3_.text)
                } else {
                    val one__4_: salvo.Union10<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand> = one.let { when (it) { is salvo.Union11.U1<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U1<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.UnknownOption); is salvo.Union11.U2<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U2<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.MissingValue); is salvo.Union11.U3<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U3<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Missing); is salvo.Union11.U4<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U4<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Invalid); is salvo.Union11.U5<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U5<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Unexpected); is salvo.Union11.U6<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U6<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Repeated); is salvo.Union11.U7<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U7<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Requires); is salvo.Union11.U8<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U8<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.Conflict); is salvo.Union11.U9<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U9<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.MissingOne); is salvo.Union11.U10<*, *, *, *, *, *, *, *, *, *, *> -> salvo.Union10.U10<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand>(it.value as salvo.std.args.UnknownCommand); else -> throw IllegalStateException("salvo: unreachable union arm") } }
                    salvo.std.core.console.println__Str_(console_, "  error: ${salvo.std.args.message(one__4_.let { when (it) { is salvo.Union10.U1<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U1<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.UnknownOption); is salvo.Union10.U2<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U2<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.MissingValue); is salvo.Union10.U3<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U3<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Missing); is salvo.Union10.U4<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U4<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Invalid); is salvo.Union10.U5<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U5<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Unexpected); is salvo.Union10.U6<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U6<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Repeated); is salvo.Union10.U7<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U7<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Requires); is salvo.Union10.U8<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U8<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.Conflict); is salvo.Union10.U9<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U9<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.MissingOne); is salvo.Union10.U10<*, *, *, *, *, *, *, *, *, *> -> salvo.Union11.U10<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>(it.value as salvo.std.args.UnknownCommand); else -> throw IllegalStateException("salvo: unreachable union arm") } })}")
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:132:5"))
        }
    }
}

fun main(args: Array<String>) {
    salvo.SalvoArgs.set(args)
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val __use__3_: salvo.std.args.__Platform_HostArgs_ = salvo.std.args.__Platform_HostArgs_()
    val __handle__4_: salvo.std.args.Args = __use__3_
    val __use__5_: salvo.std.process.__Platform_HostProcess_ = salvo.std.process.__Platform_HostProcess_()
    val __handle__6_: salvo.std.process.Process = __use__5_
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("serve", mutableListOf<String>("-p", "80", "index.html", "app.js")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("-v", mutableListOf<String>("serve", "--host=0.0.0.0", "--workers", "4", "--cert", "c.pem", "--key", "k.pem", "--output", "json", "site")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("fetch", mutableListOf<String>("--url", "https://example.com", "--header", "Accept: text/html", "--header", "X-Id: 7")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("fetch", mutableListOf<String>("--from-stdin")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("serve", mutableListOf<String>("-p", "0", "--output", "xml", "--cert", "c.pem")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("fetch", mutableListOf<String>("--url", "u", "--file", "f")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("deploy", mutableListOf<String>()))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("--help", mutableListOf<String>()))
    salvo.main.show(__handle__2_, salvo.std.core.list.List__T_TArray_("serve", mutableListOf<String>("--help")))
    val tool: Tool = salvo.std.args.argsOrExit(__handle__2_, __handle__6_, __handle__4_.args(), ::argSpec__SpecTool_, ::fromFound__Found_OkToolOrErrsNonEmptyListArgError_)
    salvo.std.core.console.println__Str_(__handle__2_, "argv: ${salvo.main.describe(tool)}")
}

fun argSpec__SpecTool_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    var commandFields: Int = 0
    val required: Boolean = false
    val many: Boolean = false
    var switch: Boolean = false
    val defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    switch = true
    if (exclusive) {
        salvo.std.args.addOne(groups, "verbose", required, "Print more.")
    }
    var short: Char? = null
    short = 'v'
    val short__1_: Char = short!!
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "verbose", short = short__1_, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Print more.", defaultText = defaultText, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    commandFields = (commandFields + 1)
    val child: salvo.std.args.Spec = salvo.main.argSpec__SpecServe_()
    salvo.std.core.list.addPlatform_(commands, salvo.std.args.CmdSpec(name = child.name, about = child.about))
    val child__2_: salvo.std.args.Spec = salvo.main.argSpec__SpecFetch_()
    salvo.std.core.list.addPlatform_(commands, salvo.std.args.CmdSpec(name = child__2_.name, about = child__2_.about))
    val name: String = salvo.std.args.commandName("Tool")
    return salvo.std.args.Spec(name = name, about = "A toy file server.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkToolOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<Tool, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val s: salvo.std.args.Spec = salvo.main.argSpec__SpecServe_()
    if (salvo.std.args.isCommand(found, s.name)) {
        val r: salvo.Union2<Serve, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.std.args.parseNamed(found.rest, found.path, ::argSpec__SpecServe_, ::fromFound__Found_OkServeOrErrsNonEmptyListArgError_)
        salvo.std.args.groupErrors(errors, r, 0)
    }
    val s__1_: salvo.std.args.Spec = salvo.main.argSpec__SpecFetch_()
    if (salvo.std.args.isCommand(found, s__1_.name)) {
        val r: salvo.Union2<Fetch, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.std.args.parseNamed(found.rest, found.path, ::argSpec__SpecFetch_, ::fromFound__Found_OkFetchOrErrsNonEmptyListArgError_)
        salvo.std.args.groupErrors(errors, r, 0)
    }
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<Tool, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<Tool, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(Tool(verbose = salvo.std.args.eval(fun(): Boolean {
        return salvo.std.args.given(found, "verbose")
    }), command = salvo.std.args.eval(fun(): salvo.Union2<Serve, Fetch>? {
        val s: salvo.std.args.Spec = salvo.main.argSpec__SpecServe_()
        if (salvo.std.args.isCommand(found, s.name)) {
            return salvo.Union2.U1<Serve, Fetch>(salvo.std.args.built(salvo.std.args.parseNamed(found.rest, found.path, ::argSpec__SpecServe_, ::fromFound__Found_OkServeOrErrsNonEmptyListArgError_)))
        }
        val s__2_: salvo.std.args.Spec = salvo.main.argSpec__SpecFetch_()
        if (salvo.std.args.isCommand(found, s__2_.name)) {
            return salvo.Union2.U2<Serve, Fetch>(salvo.std.args.built(salvo.std.args.parseNamed(found.rest, found.path, ::argSpec__SpecFetch_, ::fromFound__Found_OkFetchOrErrsNonEmptyListArgError_)))
        }
        return null
    }))))
}

fun argSpec__SpecServe_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    val child: salvo.std.args.Spec = salvo.main.argSpec__SpecNet_()
    salvo.std.args.mergeGroup(opts, groups, child, "net", "flat", null)
    val required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    var defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    defaultText = "${kotlin.run {
        val __default__1_: Int = 8080
        (if (!(salvo.std.core.range.InRange_qualifies_(__default__1_, 1, 65535))) throw AssertionError(("salvo: " + ("the default for field `port` is not `InRange(1, 65535) Int`") + " at main:36:16")) else Unit)
        __default__1_
    }}"
    if (exclusive) {
        salvo.std.args.addOne(groups, "port", required, "Port to listen on.")
    }
    var short: Char? = null
    short = 'p'
    val short__2_: Char = short!!
    val defaultText__3_: String = defaultText!!
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "port", short = short__2_, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Port to listen on.", defaultText = defaultText__3_, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    val required__4_: Boolean = false
    val many__5_: Boolean = false
    val switch__6_: Boolean = false
    var defaultText__7_: String? = null
    val choices__8_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__9_: Boolean = false
    defaultText__7_ = "text"
    salvo.std.core.list.addPlatform_(choices__8_, salvo.std.args.literalText("\"json\""))
    salvo.std.core.list.addPlatform_(choices__8_, salvo.std.args.literalText("\"text\""))
    if (exclusive__9_) {
        salvo.std.args.addOne(groups, "output", required__4_, "Output format.")
    }
    val short__10_: Char? = null
    val defaultText__11_: String = defaultText__7_!!
    val opt__12_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "output", short = short__10_, takesValue = !(switch__6_), repeats = many__5_, required = (required__4_ && !(exclusive__9_)), help = "Output format.", defaultText = defaultText__11_, choices = choices__8_, group = null)
    if ((!(exclusive__9_) || !(salvo.std.core.list.isEmpty(opt__12_.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt__12_)
    }
    val child__13_: salvo.std.args.Spec = salvo.main.argSpec__SpecTls_()
    salvo.std.args.mergeGroup(opts, groups, child__13_, "tls", "together", "TLS (give both or neither).")
    var required__14_: Boolean = false
    var many__15_: Boolean = false
    val switch__16_: Boolean = false
    val defaultText__17_: String? = null
    val choices__18_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__19_: Boolean = false
    many__15_ = true
    required__14_ = true
    if (exclusive__19_) {
        salvo.std.args.addOne(groups, "files", required__14_, "Files to serve.")
    }
    val short__20_: Char? = null
    val opt__21_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "files", short = short__20_, takesValue = !(switch__16_), repeats = many__15_, required = (required__14_ && !(exclusive__19_)), help = "Files to serve.", defaultText = defaultText__17_, choices = choices__18_, group = null)
    if (exclusive__19_) {
        throw AssertionError(("salvo: " + ("positional `files` is a choice of option groups") + " at main:49:16"))
    }
    salvo.std.core.list.addPlatform_(args, salvo.std.args.ArgSpec(field = opt__21_.field, help = opt__21_.help, required = opt__21_.required, many = opt__21_.repeats))
    val name: String = salvo.std.args.commandName("Serve")
    return salvo.std.args.Spec(name = name, about = "Serve files over HTTP.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun fromFound__Found_OkServeOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<Serve, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val r: salvo.Union2<Net, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.main.fromFound__Found_OkNetOrErrsNonEmptyListArgError_(found)
    salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("port", positional)
    var what: String = "a valid value"
    what = "an integer"
    salvo.std.args.checkValue(errors, found, "port", shown, what, fun(v: Int): String? {
        return (if (!(salvo.std.core.range.InRange_qualifies_(v, 1, 65535))) {
            "${v} is not in 1..65535"
        } else {
            null
        })
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    val s: salvo.std.args.Spec = salvo.main.argSpec__SpecTls_()
    if (salvo.std.args.anyGiven(found, s)) {
        val r: salvo.Union2<Tls, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.main.fromFound__Found_OkTlsOrErrsNonEmptyListArgError_(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    var positional__1_: Boolean = false
    positional__1_ = true
    val shown__2_: String = salvo.std.args.shownName("files", positional__1_)
    val what__3_: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "files", shown__2_, what__3_, fun(_v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<Serve, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<Serve, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(Serve(net = salvo.std.args.eval(fun(): Net {
        return salvo.std.args.built(salvo.main.fromFound__Found_OkNetOrErrsNonEmptyListArgError_(found))
    }), port = salvo.std.args.eval(fun(): Int {
        return salvo.std.args.readValue(found, "port", kotlin.run {
            val __default__4_: Int = 8080
            (if (!(salvo.std.core.range.InRange_qualifies_(__default__4_, 1, 65535))) throw AssertionError(("salvo: " + ("the default for field `port` is not `InRange(1, 65535) Int`") + " at main:36:16")) else Unit)
            __default__4_
        }, fun(v: Int): Int? {
            return (if (salvo.std.core.range.InRange_qualifies_(v, 1, 65535)) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    }), output = salvo.std.args.eval(fun(): String {
        val v: String? = salvo.std.args.valueOf(found, "output")
        if (!((v == null))) {
            if ((v != null && (v == "json"))) {
                val v__5_: String = v!!
                return v__5_
            }
            if ((v != null && (v == "text"))) {
                val v__6_: String = v!!
                return v__6_
            }
        }
        return "text"
    }), tls = salvo.std.args.eval(fun(): Tls? {
        val s: salvo.std.args.Spec = salvo.main.argSpec__SpecTls_()
        if (salvo.std.args.anyGiven(found, s)) {
            return salvo.std.args.built(salvo.main.fromFound__Found_OkTlsOrErrsNonEmptyListArgError_(found))
        }
        return null
    }), files = salvo.std.args.eval(fun(): List<String> {
        val all: List<String> = salvo.std.args.readAll(found, "files", { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
        if (salvo.std.core.nonempty.NonEmpty_qualifies_(all, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
            return all
        }
        return throw AssertionError(("salvo: " + ("`files` was checked as required") + " at main:49:16"))
    }))))
}

fun argSpec__SpecNet_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    val required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    var defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    defaultText = "127.0.0.1"
    if (exclusive) {
        salvo.std.args.addOne(groups, "host", required, "Address to bind.")
    }
    val short: Char? = null
    val defaultText__1_: String = defaultText!!
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "host", short = short, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Address to bind.", defaultText = defaultText__1_, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    val required__2_: Boolean = false
    val many__3_: Boolean = false
    val switch__4_: Boolean = false
    val defaultText__5_: String? = null
    val choices__6_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__7_: Boolean = false
    if (exclusive__7_) {
        salvo.std.args.addOne(groups, "workers", required__2_, "Connections served at once.")
    }
    val short__8_: Char? = null
    val opt__9_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "workers", short = short__8_, takesValue = !(switch__4_), repeats = many__3_, required = (required__2_ && !(exclusive__7_)), help = "Connections served at once.", defaultText = defaultText__5_, choices = choices__6_, group = null)
    if ((!(exclusive__7_) || !(salvo.std.core.list.isEmpty(opt__9_.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt__9_)
    }
    val name: String = salvo.std.args.commandName("Net")
    return salvo.std.args.Spec(name = name, about = "Network options.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkNetOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<Net, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("host", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "host", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("workers", positional__1_)
    var what__3_: String = "a valid value"
    what__3_ = "an integer"
    salvo.std.args.checkValue(errors, found, "workers", shown__2_, what__3_, fun(_v: Int): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<Net, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<Net, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(Net(host = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "host", "127.0.0.1", fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    }), workers = salvo.std.args.eval(fun(): Int? {
        return salvo.std.args.readOptional(found, "workers", { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    }))))
}

fun argSpec__SpecTls_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    var required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    val defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    required = true
    if (exclusive) {
        salvo.std.args.addOne(groups, "cert", required, "Certificate file.")
    }
    val short: Char? = null
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "cert", short = short, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Certificate file.", defaultText = defaultText, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    var required__1_: Boolean = false
    val many__2_: Boolean = false
    val switch__3_: Boolean = false
    val defaultText__4_: String? = null
    val choices__5_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__6_: Boolean = false
    required__1_ = true
    if (exclusive__6_) {
        salvo.std.args.addOne(groups, "key", required__1_, "Private key file.")
    }
    val short__7_: Char? = null
    val opt__8_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "key", short = short__7_, takesValue = !(switch__3_), repeats = many__2_, required = (required__1_ && !(exclusive__6_)), help = "Private key file.", defaultText = defaultText__4_, choices = choices__5_, group = null)
    if ((!(exclusive__6_) || !(salvo.std.core.list.isEmpty(opt__8_.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt__8_)
    }
    val name: String = salvo.std.args.commandName("Tls")
    return salvo.std.args.Spec(name = name, about = null, opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkTlsOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<Tls, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("cert", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "cert", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("key", positional__1_)
    val what__3_: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "key", shown__2_, what__3_, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<Tls, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<Tls, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(Tls(cert = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "cert", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    }), key = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "key", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    }))))
}

fun argSpec__SpecFetch_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    var required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    val defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    var exclusive: Boolean = false
    required = true
    val child: salvo.std.args.Spec = salvo.main.argSpec__SpecFromUrl_()
    salvo.std.args.mergeGroup(opts, groups, child, "source/FromUrl", "arm", null)
    exclusive = true
    val child__1_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromFile_()
    salvo.std.args.mergeGroup(opts, groups, child__1_, "source/FromFile", "arm", null)
    exclusive = true
    val child__2_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromStdin_()
    salvo.std.args.mergeGroup(opts, groups, child__2_, "source/FromStdin", "arm", null)
    exclusive = true
    if (exclusive) {
        salvo.std.args.addOne(groups, "source", required, "Where to read.")
    }
    val short: Char? = null
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "source", short = short, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Where to read.", defaultText = defaultText, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    val required__3_: Boolean = false
    var many__4_: Boolean = false
    val switch__5_: Boolean = false
    val defaultText__6_: String? = null
    val choices__7_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__8_: Boolean = false
    many__4_ = true
    if (exclusive__8_) {
        salvo.std.args.addOne(groups, "header", required__3_, "A header line to send; repeatable.")
    }
    val short__9_: Char? = null
    val opt__10_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "header", short = short__9_, takesValue = !(switch__5_), repeats = many__4_, required = (required__3_ && !(exclusive__8_)), help = "A header line to send; repeatable.", defaultText = defaultText__6_, choices = choices__7_, group = null)
    if ((!(exclusive__8_) || !(salvo.std.core.list.isEmpty(opt__10_.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt__10_)
    }
    val name: String = salvo.std.args.commandName("Fetch")
    return salvo.std.args.Spec(name = name, about = "Fetch a document.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun fromFound__Found_OkFetchOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<Fetch, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val s: salvo.std.args.Spec = salvo.main.argSpec__SpecFromUrl_()
    if (salvo.std.args.anyGiven(found, s)) {
        val r: salvo.Union2<FromUrl, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.main.fromFound__Found_OkFromUrlOrErrsNonEmptyListArgError_(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val s__1_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromFile_()
    if (salvo.std.args.anyGiven(found, s__1_)) {
        val r: salvo.Union2<FromFile, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.main.fromFound__Found_OkFromFileOrErrsNonEmptyListArgError_(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val s__2_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromStdin_()
    if (salvo.std.args.anyGiven(found, s__2_)) {
        val r: salvo.Union2<FromStdin, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> = salvo.main.fromFound__Found_OkFromStdinOrErrsNonEmptyListArgError_(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("header", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "header", shown, what, fun(_v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<Fetch, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<Fetch, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(Fetch(source = salvo.std.args.eval(fun(): salvo.Union3<FromUrl, FromFile, FromStdin> {
        val s: salvo.std.args.Spec = salvo.main.argSpec__SpecFromUrl_()
        if (salvo.std.args.anyGiven(found, s)) {
            return salvo.Union3.U1<FromUrl, FromFile, FromStdin>(salvo.std.args.built(salvo.main.fromFound__Found_OkFromUrlOrErrsNonEmptyListArgError_(found)))
        }
        val s__3_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromFile_()
        if (salvo.std.args.anyGiven(found, s__3_)) {
            return salvo.Union3.U2<FromUrl, FromFile, FromStdin>(salvo.std.args.built(salvo.main.fromFound__Found_OkFromFileOrErrsNonEmptyListArgError_(found)))
        }
        val s__4_: salvo.std.args.Spec = salvo.main.argSpec__SpecFromStdin_()
        if (salvo.std.args.anyGiven(found, s__4_)) {
            return salvo.Union3.U3<FromUrl, FromFile, FromStdin>(salvo.std.args.built(salvo.main.fromFound__Found_OkFromStdinOrErrsNonEmptyListArgError_(found)))
        }
        val v: String? = salvo.std.args.valueOf(found, "source")
        if (!((v == null))) {
        }
        return throw AssertionError(("salvo: " + ("`source` was checked as required") + " at main:73:5"))
    }), header = salvo.std.args.eval(fun(): List<String> {
        val all: List<String> = salvo.std.args.readAll(found, "header", { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
        kotlin.run {
            return all
        }
        return throw AssertionError(("salvo: " + ("`header` was checked as required") + " at main:75:5"))
    }))))
}

fun argSpec__SpecFromUrl_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    var required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    val defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    required = true
    if (exclusive) {
        salvo.std.args.addOne(groups, "url", required, "Where to fetch from.")
    }
    val short: Char? = null
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "url", short = short, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "Where to fetch from.", defaultText = defaultText, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    val required__1_: Boolean = false
    val many__2_: Boolean = false
    val switch__3_: Boolean = false
    var defaultText__4_: String? = null
    val choices__5_: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive__6_: Boolean = false
    defaultText__4_ = "${30}"
    if (exclusive__6_) {
        salvo.std.args.addOne(groups, "timeout", required__1_, "Seconds to wait.")
    }
    val short__7_: Char? = null
    val defaultText__8_: String = defaultText__4_!!
    val opt__9_: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "timeout", short = short__7_, takesValue = !(switch__3_), repeats = many__2_, required = (required__1_ && !(exclusive__6_)), help = "Seconds to wait.", defaultText = defaultText__8_, choices = choices__5_, group = null)
    if ((!(exclusive__6_) || !(salvo.std.core.list.isEmpty(opt__9_.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt__9_)
    }
    val name: String = salvo.std.args.commandName("FromUrl")
    return salvo.std.args.Spec(name = name, about = null, opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkFromUrlOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<FromUrl, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("url", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "url", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("timeout", positional__1_)
    var what__3_: String = "a valid value"
    what__3_ = "an integer"
    salvo.std.args.checkValue(errors, found, "timeout", shown__2_, what__3_, fun(v: Int): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<FromUrl, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<FromUrl, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(FromUrl(url = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "url", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    }), timeout = salvo.std.args.eval(fun(): Int {
        return salvo.std.args.readValue(found, "timeout", 30, fun(v: Int): Int? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_IntOpt_(__a0_) })
    }))))
}

fun argSpec__SpecFromFile_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    var required: Boolean = false
    val many: Boolean = false
    val switch: Boolean = false
    val defaultText: String? = null
    val choices: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val exclusive: Boolean = false
    required = true
    if (exclusive) {
        salvo.std.args.addOne(groups, "file", required, "A file to read instead.")
    }
    val short: Char? = null
    val opt: salvo.std.args.OptSpec = salvo.std.args.OptSpec(field = "file", short = short, takesValue = !(switch), repeats = many, required = (required && !(exclusive)), help = "A file to read instead.", defaultText = defaultText, choices = choices, group = null)
    if ((!(exclusive) || !(salvo.std.core.list.isEmpty(opt.choices)))) {
        salvo.std.core.list.addPlatform_(opts, opt)
    }
    val name: String = salvo.std.args.commandName("FromFile")
    return salvo.std.args.Spec(name = name, about = null, opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkFromFileOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<FromFile, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("file", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "file", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<FromFile, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<FromFile, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(FromFile(file = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "file", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.fromStr__Str_StrOpt_(__a0_) })
    }))))
}

fun argSpec__SpecFromStdin_(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    val name: String = salvo.std.args.commandName("FromStdin")
    return salvo.std.args.Spec(name = name, about = "Read standard input.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun fromFound__Found_OkFromStdinOrErrsNonEmptyListArgError_(found: salvo.std.args.Found): salvo.Union2<FromStdin, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>> = mutableListOf<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.Union2.U2<FromStdin, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Errs(errors))
    }
    return salvo.Union2.U1<FromStdin, List<salvo.Union11<salvo.std.args.UnknownOption, salvo.std.args.MissingValue, salvo.std.args.Missing, salvo.std.args.Invalid, salvo.std.args.Unexpected, salvo.std.args.Repeated, salvo.std.args.Requires, salvo.std.args.Conflict, salvo.std.args.MissingOne, salvo.std.args.UnknownCommand, salvo.std.args.HelpRequested>>>(salvo.std.core.result.Ok(FromStdin()))
}

