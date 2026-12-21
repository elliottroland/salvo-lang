package salvo.main

data class Tool(
    val verbose: Boolean,
    val command: ServeOrFetch?,
)

object __Codec_Tool_ : salvo.WireCodec<Tool> {
    override fun enc(v: Tool, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.verbose, out)
        salvo.OptCodec(salvo.unions.salvo_main_ServeOrFetchCodec()).enc(v.command, out)
    }
    override fun dec(inp: salvo.WireIn): Tool = Tool(salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.unions.salvo_main_ServeOrFetchCodec()).dec(inp))
}

fun Tool_arg_spec(): salvo.std.args.Spec {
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
    val child: salvo.std.args.Spec = salvo.main.Serve_arg_spec()
    salvo.std.core.list.addPlatform_(commands, salvo.std.args.CmdSpec(name = child.name, about = child.about))
    val child__2_: salvo.std.args.Spec = salvo.main.Fetch_arg_spec()
    salvo.std.core.list.addPlatform_(commands, salvo.std.args.CmdSpec(name = child__2_.name, about = child__2_.about))
    val name: String = salvo.std.args.commandName("Tool")
    return salvo.std.args.Spec(name = name, about = "A toy file server.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun Tool_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<Tool, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val s: salvo.std.args.Spec = salvo.main.Serve_arg_spec()
    if (salvo.std.args.isCommand(found, s.name)) {
        val r: salvo.std.core.result.Result<Serve, List<salvo.std.args.ArgError>> = salvo.std.args.parseNamed(found.rest, found.path, ::Serve_arg_spec, ::Serve_from_found)
        salvo.std.args.groupErrors(errors, r, 0)
    }
    val s__1_: salvo.std.args.Spec = salvo.main.Fetch_arg_spec()
    if (salvo.std.args.isCommand(found, s__1_.name)) {
        val r: salvo.std.core.result.Result<Fetch, List<salvo.std.args.ArgError>> = salvo.std.args.parseNamed(found.rest, found.path, ::Fetch_arg_spec, ::Fetch_from_found)
        salvo.std.args.groupErrors(errors, r, 0)
    }
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<Tool, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<Tool, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:15:30\u001Fmain/Tool.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Tool, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<Tool, List<salvo.std.args.ArgError>>(Tool(verbose = salvo.std.args.eval(fun(): Boolean {
        return salvo.std.args.given(found, "verbose")
    }), command = salvo.std.args.eval(fun(): ServeOrFetch? {
        val s: salvo.std.args.Spec = salvo.main.Serve_arg_spec()
        if (salvo.std.args.isCommand(found, s.name)) {
            return ServeOrFetch.Serve(salvo.std.args.built(salvo.std.args.parseNamed(found.rest, found.path, ::Serve_arg_spec, ::Serve_from_found)))
        }
        val s__2_: salvo.std.args.Spec = salvo.main.Fetch_arg_spec()
        if (salvo.std.args.isCommand(found, s__2_.name)) {
            return ServeOrFetch.Fetch(salvo.std.args.built(salvo.std.args.parseNamed(found.rest, found.path, ::Fetch_arg_spec, ::Fetch_from_found)))
        }
        return null
    }))), "returned\u001Fmain:15:30\u001Fmain/Tool.from_found")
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
        salvo.OneOfCodec(salvo.StrCodec, setOf<kotlin.Any?>("json", "text")).enc(v.output, out)
        salvo.OptCodec(__Codec_Tls_).enc(v.tls, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.files, out)
    }
    override fun dec(inp: salvo.WireIn): Serve = Serve(__Codec_Net_.dec(inp), salvo.IntCodec.dec(inp), salvo.OneOfCodec(salvo.StrCodec, setOf<kotlin.Any?>("json", "text")).dec(inp), salvo.OptCodec(__Codec_Tls_).dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp))
}

fun Serve_arg_spec(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    val child: salvo.std.args.Spec = salvo.main.Net_arg_spec()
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
    val child__13_: salvo.std.args.Spec = salvo.main.Tls_arg_spec()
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
fun Serve_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<Serve, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val r: salvo.std.core.result.Result<Net, List<salvo.std.args.ArgError>> = salvo.main.Net_from_found(found)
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
    }, { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
    val s: salvo.std.args.Spec = salvo.main.Tls_arg_spec()
    if (salvo.std.args.anyGiven(found, s)) {
        val r: salvo.std.core.result.Result<Tls, List<salvo.std.args.ArgError>> = salvo.main.Tls_from_found(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    var positional__1_: Boolean = false
    positional__1_ = true
    val shown__2_: String = salvo.std.args.shownName("files", positional__1_)
    val what__3_: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "files", shown__2_, what__3_, fun(_v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<Serve, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<Serve, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:26:31\u001Fmain/Serve.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Serve, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<Serve, List<salvo.std.args.ArgError>>(Serve(net = salvo.std.args.eval(fun(): Net {
        return salvo.std.args.built(salvo.main.Net_from_found(found))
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
        }, { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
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
        val s: salvo.std.args.Spec = salvo.main.Tls_arg_spec()
        if (salvo.std.args.anyGiven(found, s)) {
            return salvo.std.args.built(salvo.main.Tls_from_found(found))
        }
        return null
    }), files = salvo.std.args.eval(fun(): List<String> {
        val all: List<String> = salvo.std.args.readAll(found, "files", { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
        if (salvo.std.core.nonempty.NonEmpty_qualifies_(all, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
            return all
        }
        return throw AssertionError(("salvo: " + ("`files` was checked as required") + " at main:49:16"))
    }))), "returned\u001Fmain:26:31\u001Fmain/Serve.from_found")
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

fun Net_arg_spec(): salvo.std.args.Spec {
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

fun Net_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<Net, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("host", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "host", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("workers", positional__1_)
    var what__3_: String = "a valid value"
    what__3_ = "an integer"
    salvo.std.args.checkValue(errors, found, "workers", shown__2_, what__3_, fun(_v: Int): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<Net, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<Net, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:53:29\u001Fmain/Net.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Net, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<Net, List<salvo.std.args.ArgError>>(Net(host = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "host", "127.0.0.1", fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    }), workers = salvo.std.args.eval(fun(): Int? {
        return salvo.std.args.readOptional(found, "workers", { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
    }))), "returned\u001Fmain:53:29\u001Fmain/Net.from_found")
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

fun Tls_arg_spec(): salvo.std.args.Spec {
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

fun Tls_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<Tls, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("cert", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "cert", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("key", positional__1_)
    val what__3_: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "key", shown__2_, what__3_, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<Tls, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<Tls, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:60:29\u001Fmain/Tls.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Tls, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<Tls, List<salvo.std.args.ArgError>>(Tls(cert = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "cert", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    }), key = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "key", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    }))), "returned\u001Fmain:60:29\u001Fmain/Tls.from_found")
}

data class Fetch(
    val source: InputSource,
    val header: List<String>,
)

object __Codec_Fetch_ : salvo.WireCodec<Fetch> {
    override fun enc(v: Fetch, out: salvo.WireOut) {
        salvo.unions.salvo_main_InputSourceCodec().enc(v.source, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.header, out)
    }
    override fun dec(inp: salvo.WireIn): Fetch = Fetch(salvo.unions.salvo_main_InputSourceCodec().dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp))
}

fun Fetch_arg_spec(): salvo.std.args.Spec {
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
    val child: salvo.std.args.Spec = salvo.main.FromUrl_arg_spec()
    salvo.std.args.mergeGroup(opts, groups, child, "source/FromUrl", "arm", null)
    exclusive = true
    val child__1_: salvo.std.args.Spec = salvo.main.FromFile_arg_spec()
    salvo.std.args.mergeGroup(opts, groups, child__1_, "source/FromFile", "arm", null)
    exclusive = true
    val child__2_: salvo.std.args.Spec = salvo.main.FromStdin_arg_spec()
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
fun Fetch_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<Fetch, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val s: salvo.std.args.Spec = salvo.main.FromUrl_arg_spec()
    if (salvo.std.args.anyGiven(found, s)) {
        val r: salvo.std.core.result.Result<FromUrl, List<salvo.std.args.ArgError>> = salvo.main.FromUrl_from_found(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val s__1_: salvo.std.args.Spec = salvo.main.FromFile_arg_spec()
    if (salvo.std.args.anyGiven(found, s__1_)) {
        val r: salvo.std.core.result.Result<FromFile, List<salvo.std.args.ArgError>> = salvo.main.FromFile_from_found(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val s__2_: salvo.std.args.Spec = salvo.main.FromStdin_arg_spec()
    if (salvo.std.args.anyGiven(found, s__2_)) {
        val r: salvo.std.core.result.Result<FromStdin, List<salvo.std.args.ArgError>> = salvo.main.FromStdin_from_found(found)
        salvo.std.args.groupErrors(errors, r, salvo.std.core.list.sizePlatform_(found.errors))
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("header", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "header", shown, what, fun(_v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<Fetch, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<Fetch, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:68:31\u001Fmain/Fetch.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Fetch, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<Fetch, List<salvo.std.args.ArgError>>(Fetch(source = salvo.std.args.eval(fun(): InputSource {
        val s: salvo.std.args.Spec = salvo.main.FromUrl_arg_spec()
        if (salvo.std.args.anyGiven(found, s)) {
            return InputSource.FromUrl(salvo.std.args.built(salvo.main.FromUrl_from_found(found)))
        }
        val s__3_: salvo.std.args.Spec = salvo.main.FromFile_arg_spec()
        if (salvo.std.args.anyGiven(found, s__3_)) {
            return InputSource.FromFile(salvo.std.args.built(salvo.main.FromFile_from_found(found)))
        }
        val s__4_: salvo.std.args.Spec = salvo.main.FromStdin_arg_spec()
        if (salvo.std.args.anyGiven(found, s__4_)) {
            return InputSource.FromStdin(salvo.std.args.built(salvo.main.FromStdin_from_found(found)))
        }
        val v: String? = salvo.std.args.valueOf(found, "source")
        if (!((v == null))) {
        }
        return throw AssertionError(("salvo: " + ("`source` was checked as required") + " at main:73:5"))
    }), header = salvo.std.args.eval(fun(): List<String> {
        val all: List<String> = salvo.std.args.readAll(found, "header", { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
        kotlin.run {
            return all
        }
        return throw AssertionError(("salvo: " + ("`header` was checked as required") + " at main:75:5"))
    }))), "returned\u001Fmain:68:31\u001Fmain/Fetch.from_found")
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

fun FromUrl_arg_spec(): salvo.std.args.Spec {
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

fun FromUrl_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<FromUrl, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("url", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "url", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    val positional__1_: Boolean = false
    val shown__2_: String = salvo.std.args.shownName("timeout", positional__1_)
    var what__3_: String = "a valid value"
    what__3_ = "an integer"
    salvo.std.args.checkValue(errors, found, "timeout", shown__2_, what__3_, fun(v: Int): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<FromUrl, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<FromUrl, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:78:33\u001Fmain/FromUrl.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<FromUrl, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<FromUrl, List<salvo.std.args.ArgError>>(FromUrl(url = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "url", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    }), timeout = salvo.std.args.eval(fun(): Int {
        return salvo.std.args.readValue(found, "timeout", 30, fun(v: Int): Int? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Int_from_str(__a0_) })
    }))), "returned\u001Fmain:78:33\u001Fmain/FromUrl.from_found")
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

fun FromFile_arg_spec(): salvo.std.args.Spec {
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

fun FromFile_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<FromFile, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    val positional: Boolean = false
    val shown: String = salvo.std.args.shownName("file", positional)
    val what: String = "a valid value"
    salvo.std.args.checkValue(errors, found, "file", shown, what, fun(v: String): String? {
        return null
    }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<FromFile, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<FromFile, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:85:34\u001Fmain/FromFile.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<FromFile, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<FromFile, List<salvo.std.args.ArgError>>(FromFile(file = salvo.std.args.eval(fun(): String {
        return salvo.std.args.readValue(found, "file", null, fun(v: String): String? {
            return (if (true) {
                v
            } else {
                null
            })
        }, { __a0_ -> salvo.std.core.string.Str_from_str(__a0_) })
    }))), "returned\u001Fmain:85:34\u001Fmain/FromFile.from_found")
}

class FromStdin

object __Codec_FromStdin_ : salvo.WireCodec<FromStdin> {
    override fun enc(v: FromStdin, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): FromStdin = FromStdin()
}

fun FromStdin_arg_spec(): salvo.std.args.Spec {
    val opts: salvo.platform.std.core.list.MutList<salvo.std.args.OptSpec> = mutableListOf<salvo.std.args.OptSpec>()
    val args: salvo.platform.std.core.list.MutList<salvo.std.args.ArgSpec> = mutableListOf<salvo.std.args.ArgSpec>()
    val groups: salvo.platform.std.core.list.MutList<salvo.std.args.GroupSpec> = mutableListOf<salvo.std.args.GroupSpec>()
    val commands: salvo.platform.std.core.list.MutList<salvo.std.args.CmdSpec> = mutableListOf<salvo.std.args.CmdSpec>()
    val commandRequired: Boolean = false
    val commandFields: Int = 0
    val name: String = salvo.std.args.commandName("FromStdin")
    return salvo.std.args.Spec(name = name, about = "Read standard input.", opts = opts, args = args, groups = groups, commands = commands, commandRequired = commandRequired, commandFields = commandFields)
}

fun FromStdin_from_found(found: salvo.std.args.Found): salvo.std.core.result.Result<FromStdin, List<salvo.std.args.ArgError>> {
    val errors: salvo.platform.std.core.list.MutList<salvo.std.args.ArgError> = mutableListOf<salvo.std.args.ArgError>()
    for (e in salvo.platform.std.core.list.each(found.errors)) {
        salvo.std.core.list.addPlatform_(errors, e)
    }
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return salvo.returnedAt<salvo.std.core.result.Result<FromStdin, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Err<FromStdin, List<salvo.std.args.ArgError>>(errors), "returned\u001Fmain:91:35\u001Fmain/FromStdin.from_found")
    }
    return salvo.returnedAt<salvo.std.core.result.Result<FromStdin, List<salvo.std.args.ArgError>>>(salvo.std.core.result.Result.Ok<FromStdin, List<salvo.std.args.ArgError>>(FromStdin()), "returned\u001Fmain:91:35\u001Fmain/FromStdin.from_found")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(t: Tool): String {
    val c: ServeOrFetch? = t.command
    return when {
        (c is ServeOrFetch.Serve) -> {
            val cServe: Serve = ((c as ServeOrFetch.Serve).value as Serve)
            val tls: Tls? = cServe.tls
            val secure: String = (if ((tls != null)) {
                val tlsSome: Tls = tls!!
                "tls ${tlsSome.cert}"
            } else {
                "plain"
            })
            return "serve ${salvo.std.core.string.joinPlatform_(cServe.files, ",")} on ${cServe.net.host}:${cServe.port} as ${cServe.output}, ${secure}, ${when {
                (cServe.net.workers != null) -> {
                    val __kept1_: Int = cServe.net.workers!!
                    __kept1_
                }
                else -> {
                    1
                }
            }} worker(s)"
        }
        (c is ServeOrFetch.Fetch) -> {
            val cFetch: Fetch = ((c as ServeOrFetch.Fetch).value as Fetch)
            val s: InputSource = cFetch.source
            val from: String = when {
                (s is InputSource.FromUrl) -> {
                    val sFromurl: FromUrl = ((s as InputSource.FromUrl).value as FromUrl)
                    "${sFromurl.url} (timeout ${sFromurl.timeout}s)"
                }
                (s is InputSource.FromFile) -> {
                    val sFromfile: FromFile = ((s as InputSource.FromFile).value as FromFile)
                    "file ${sFromfile.file}"
                }
                (s is InputSource.FromStdin) -> {
                    val s__1_: FromStdin = ((s as InputSource.FromStdin).value as FromStdin)
                    "standard input"
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:108:24"))
                }
            }
            return "fetch ${from} with ${salvo.std.core.list.sizePlatform_(cFetch.header)} header(s)"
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
    salvo.std.core.console.Str_println(console_, "\$ tool ${salvo.std.core.string.joinPlatform_(line, " ")}")
    val r: salvo.std.core.result.Result<Tool, List<salvo.std.args.ArgError>> = salvo.std.args.parseArgs(line, ::Tool_arg_spec, ::Tool_from_found)
    when {
        (r is salvo.std.core.result.Result.Ok<*, *>) -> {
            val rOk: Tool = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Tool)
            val loud: String = (if (rOk.verbose) {
                " (verbose)"
            } else {
                ""
            })
            salvo.std.core.console.Str_println(console_, "  ${salvo.main.describe(rOk)}${loud}")
        }
        (r is salvo.std.core.result.Result.Err<*, *>) -> {
            val rErr: List<salvo.std.args.ArgError> = ((r as salvo.std.core.result.Result.Err<*, *>).value as List<salvo.std.args.ArgError>)
            for (e in salvo.platform.std.core.list.each(rErr)) {
                val one: salvo.std.args.ArgError = e
                if ((one is salvo.std.args.ArgError.HelpRequested)) {
                    val oneHelprequested: salvo.std.args.HelpRequested = ((one as salvo.std.args.ArgError.HelpRequested).value as salvo.std.args.HelpRequested)
                    console_.print(oneHelprequested.text)
                } else {
                    salvo.std.core.console.Str_println(console_, "  error: ${salvo.std.args.message(one)}")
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
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("serve", mutableListOf<String>("-p", "80", "index.html", "app.js")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("-v", mutableListOf<String>("serve", "--host=0.0.0.0", "--workers", "4", "--cert", "c.pem", "--key", "k.pem", "--output", "json", "site")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("fetch", mutableListOf<String>("--url", "https://example.com", "--header", "Accept: text/html", "--header", "X-Id: 7")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("fetch", mutableListOf<String>("--from-stdin")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("serve", mutableListOf<String>("-p", "0", "--output", "xml", "--cert", "c.pem")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("fetch", mutableListOf<String>("--url", "u", "--file", "f")))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("deploy", mutableListOf<String>()))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("--help", mutableListOf<String>()))
    salvo.main.show(__handle__2_, salvo.std.core.list.List_new("serve", mutableListOf<String>("--help")))
    val tool: Tool = salvo.std.args.argsOrExit(__handle__2_, __handle__6_, __handle__4_.args(), ::Tool_arg_spec, ::Tool_from_found)
    salvo.std.core.console.Str_println(__handle__2_, "argv: ${salvo.main.describe(tool)}")
}


sealed interface ServeOrFetch {
    val value: Any?
    data class Serve(override val value: salvo.main.Serve) : ServeOrFetch
    data class Fetch(override val value: salvo.main.Fetch) : ServeOrFetch
}


sealed interface InputSource {
    val value: Any?
    data class FromUrl(override val value: salvo.main.FromUrl) : InputSource
    data class FromFile(override val value: salvo.main.FromFile) : InputSource
    data class FromStdin(override val value: salvo.main.FromStdin) : InputSource
}

