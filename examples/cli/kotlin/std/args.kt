package salvo.std.args

interface Args {
    fun args(): List<String>
}

class __Mon_Args_(
    private val inner: Args,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Args {
    override fun args(): List<String> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.args() } finally { lock.unlock() }
    }
}

interface ArgsPlatform {
    fun args(): List<String>
}

open class __Platform_Args_(private val impl: ArgsPlatform) : Args {
    override fun args(): List<String> = impl.args()
}


class __Platform_HostArgs_() : __Platform_Args_(salvo.platform.std.args.HostArgs())


sealed interface ArgError {
    val value: Any?
    data class UnknownOption(override val value: salvo.std.args.UnknownOption) : ArgError
    data class MissingValue(override val value: salvo.std.args.MissingValue) : ArgError
    data class Missing(override val value: salvo.std.args.Missing) : ArgError
    data class Invalid(override val value: salvo.std.args.Invalid) : ArgError
    data class Unexpected(override val value: salvo.std.args.Unexpected) : ArgError
    data class Repeated(override val value: salvo.std.args.Repeated) : ArgError
    data class Requires(override val value: salvo.std.args.Requires) : ArgError
    data class Conflict(override val value: salvo.std.args.Conflict) : ArgError
    data class MissingOne(override val value: salvo.std.args.MissingOne) : ArgError
    data class UnknownCommand(override val value: salvo.std.args.UnknownCommand) : ArgError
    data class HelpRequested(override val value: salvo.std.args.HelpRequested) : ArgError
}

data class UnknownOption(
    val option: String,
)

object __Codec_UnknownOption_ : salvo.WireCodec<UnknownOption> {
    override fun enc(v: UnknownOption, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.option, out)
    }
    override fun dec(inp: salvo.WireIn): UnknownOption = UnknownOption(salvo.StrCodec.dec(inp))
}

data class MissingValue(
    val option: String,
)

object __Codec_MissingValue_ : salvo.WireCodec<MissingValue> {
    override fun enc(v: MissingValue, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.option, out)
    }
    override fun dec(inp: salvo.WireIn): MissingValue = MissingValue(salvo.StrCodec.dec(inp))
}

data class Missing(
    val what: String,
)

object __Codec_Missing_ : salvo.WireCodec<Missing> {
    override fun enc(v: Missing, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.what, out)
    }
    override fun dec(inp: salvo.WireIn): Missing = Missing(salvo.StrCodec.dec(inp))
}

data class Invalid(
    val what: String,
    val value: String,
    val reason: String,
)

object __Codec_Invalid_ : salvo.WireCodec<Invalid> {
    override fun enc(v: Invalid, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.what, out)
        salvo.StrCodec.enc(v.value, out)
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): Invalid = Invalid(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Unexpected(
    val value: String,
)

object __Codec_Unexpected_ : salvo.WireCodec<Unexpected> {
    override fun enc(v: Unexpected, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): Unexpected = Unexpected(salvo.StrCodec.dec(inp))
}

data class Repeated(
    val option: String,
)

object __Codec_Repeated_ : salvo.WireCodec<Repeated> {
    override fun enc(v: Repeated, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.option, out)
    }
    override fun dec(inp: salvo.WireIn): Repeated = Repeated(salvo.StrCodec.dec(inp))
}

data class Requires(
    val option: String,
    val needs: String,
)

object __Codec_Requires_ : salvo.WireCodec<Requires> {
    override fun enc(v: Requires, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.option, out)
        salvo.StrCodec.enc(v.needs, out)
    }
    override fun dec(inp: salvo.WireIn): Requires = Requires(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Conflict(
    val option: String,
    val other: String,
)

object __Codec_Conflict_ : salvo.WireCodec<Conflict> {
    override fun enc(v: Conflict, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.option, out)
        salvo.StrCodec.enc(v.other, out)
    }
    override fun dec(inp: salvo.WireIn): Conflict = Conflict(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class MissingOne(
    val options: List<String>,
)

object __Codec_MissingOne_ : salvo.WireCodec<MissingOne> {
    override fun enc(v: MissingOne, out: salvo.WireOut) {
        salvo.ListCodec(salvo.StrCodec).enc(v.options, out)
    }
    override fun dec(inp: salvo.WireIn): MissingOne = MissingOne(salvo.ListCodec(salvo.StrCodec).dec(inp))
}

data class UnknownCommand(
    val name: String,
)

object __Codec_UnknownCommand_ : salvo.WireCodec<UnknownCommand> {
    override fun enc(v: UnknownCommand, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
    }
    override fun dec(inp: salvo.WireIn): UnknownCommand = UnknownCommand(salvo.StrCodec.dec(inp))
}

data class HelpRequested(
    val text: String,
)

object __Codec_HelpRequested_ : salvo.WireCodec<HelpRequested> {
    override fun enc(v: HelpRequested, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.text, out)
    }
    override fun dec(inp: salvo.WireIn): HelpRequested = HelpRequested(salvo.StrCodec.dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun message(e: ArgError): String {
    return when {
        (e is ArgError.UnknownOption) -> {
            val eUnknownoption: UnknownOption = ((e as ArgError.UnknownOption).value as UnknownOption)
            return "unknown option '${eUnknownoption.option}'"
        }
        (e is ArgError.MissingValue) -> {
            val eMissingvalue: MissingValue = ((e as ArgError.MissingValue).value as MissingValue)
            return "option '${eMissingvalue.option}' needs a value"
        }
        (e is ArgError.Missing) -> {
            val eMissing: Missing = ((e as ArgError.Missing).value as Missing)
            return "'${eMissing.what}' is required"
        }
        (e is ArgError.Invalid) -> {
            val eInvalid: Invalid = ((e as ArgError.Invalid).value as Invalid)
            return "invalid value '${eInvalid.value}' for '${eInvalid.what}': ${eInvalid.reason}"
        }
        (e is ArgError.Unexpected) -> {
            val eUnexpected: Unexpected = ((e as ArgError.Unexpected).value as Unexpected)
            return "unexpected argument '${eUnexpected.value}'"
        }
        (e is ArgError.Repeated) -> {
            val eRepeated: Repeated = ((e as ArgError.Repeated).value as Repeated)
            return "option '${eRepeated.option}' was given more than once"
        }
        (e is ArgError.Requires) -> {
            val eRequires: Requires = ((e as ArgError.Requires).value as Requires)
            return "'${eRequires.option}' requires '${eRequires.needs}'"
        }
        (e is ArgError.Conflict) -> {
            val eConflict: Conflict = ((e as ArgError.Conflict).value as Conflict)
            return "'${eConflict.option}' cannot be used with '${eConflict.other}'"
        }
        (e is ArgError.MissingOne) -> {
            val eMissingone: MissingOne = ((e as ArgError.MissingOne).value as MissingOne)
            return "one of '${salvo.std.core.string.joinPlatform_(eMissingone.options, "', '")}' is required"
        }
        (e is ArgError.UnknownCommand) -> {
            val eUnknowncommand: UnknownCommand = ((e as ArgError.UnknownCommand).value as UnknownCommand)
            return "unrecognized command '${eUnknowncommand.name}'"
        }
        (e is ArgError.HelpRequested) -> {
            val e__1_: HelpRequested = ((e as ArgError.HelpRequested).value as HelpRequested)
            return "help was requested"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:399:5"))
        }
    }
}

data class OptSpec(
    val field: String,
    val short: Char? = null,
    val takesValue: Boolean = true,
    val repeats: Boolean = false,
    val required: Boolean = false,
    val help: String? = null,
    val defaultText: String? = null,
    val choices: List<String> = salvo.std.core.list.List(),
    val group: String? = null,
)

object __Codec_OptSpec_ : salvo.WireCodec<OptSpec> {
    override fun enc(v: OptSpec, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.field, out)
        salvo.OptCodec(salvo.CharCodec).enc(v.short, out)
        salvo.BoolCodec.enc(v.takesValue, out)
        salvo.BoolCodec.enc(v.repeats, out)
        salvo.BoolCodec.enc(v.required, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.help, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.defaultText, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.choices, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.group, out)
    }
    override fun dec(inp: salvo.WireIn): OptSpec = OptSpec(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.CharCodec).dec(inp), salvo.BoolCodec.dec(inp), salvo.BoolCodec.dec(inp), salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GroupSpec(
    val key: String,
    val kind: String,
    val required: Boolean = false,
    val heading: String? = null,
)

object __Codec_GroupSpec_ : salvo.WireCodec<GroupSpec> {
    override fun enc(v: GroupSpec, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.key, out)
        salvo.StrCodec.enc(v.kind, out)
        salvo.BoolCodec.enc(v.required, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.heading, out)
    }
    override fun dec(inp: salvo.WireIn): GroupSpec = GroupSpec(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ArgSpec(
    val field: String,
    val help: String? = null,
    val required: Boolean = true,
    val many: Boolean = false,
)

object __Codec_ArgSpec_ : salvo.WireCodec<ArgSpec> {
    override fun enc(v: ArgSpec, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.field, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.help, out)
        salvo.BoolCodec.enc(v.required, out)
        salvo.BoolCodec.enc(v.many, out)
    }
    override fun dec(inp: salvo.WireIn): ArgSpec = ArgSpec(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.BoolCodec.dec(inp), salvo.BoolCodec.dec(inp))
}

data class Spec(
    val name: String,
    val about: String? = null,
    val opts: List<OptSpec>,
    val args: List<ArgSpec>,
    val groups: List<GroupSpec> = salvo.std.core.list.List(),
    val commands: List<CmdSpec> = salvo.std.core.list.List(),
    val commandRequired: Boolean = false,
    val commandFields: Int = 0,
)

object __Codec_Spec_ : salvo.WireCodec<Spec> {
    override fun enc(v: Spec, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.about, out)
        salvo.ListCodec(__Codec_OptSpec_).enc(v.opts, out)
        salvo.ListCodec(__Codec_ArgSpec_).enc(v.args, out)
        salvo.ListCodec(__Codec_GroupSpec_).enc(v.groups, out)
        salvo.ListCodec(__Codec_CmdSpec_).enc(v.commands, out)
        salvo.BoolCodec.enc(v.commandRequired, out)
        salvo.IntCodec.enc(v.commandFields, out)
    }
    override fun dec(inp: salvo.WireIn): Spec = Spec(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.ListCodec(__Codec_OptSpec_).dec(inp), salvo.ListCodec(__Codec_ArgSpec_).dec(inp), salvo.ListCodec(__Codec_GroupSpec_).dec(inp), salvo.ListCodec(__Codec_CmdSpec_).dec(inp), salvo.BoolCodec.dec(inp), salvo.IntCodec.dec(inp))
}

data class CmdSpec(
    val name: String,
    val about: String? = null,
)

object __Codec_CmdSpec_ : salvo.WireCodec<CmdSpec> {
    override fun enc(v: CmdSpec, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.about, out)
    }
    override fun dec(inp: salvo.WireIn): CmdSpec = CmdSpec(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

fun mergeGroup(opts: salvo.platform.std.core.list.MutList<OptSpec>, groups: salvo.platform.std.core.list.MutList<GroupSpec>, child: Spec, key: String, kind: String, heading: String?) {
    if (!(salvo.std.core.list.isEmpty(child.args))) {
        throw AssertionError(("salvo: " + ("`${key}` is a group of options, and `${child.name}` takes positionals") + " at std.args:569:9"))
    }
    salvo.std.core.list.addPlatform_(groups, GroupSpec(key = key, kind = kind, required = false, heading = when {
        (heading != null) -> {
            val heading__1_: String = heading!!
            heading__1_
        }
        else -> {
            child.about
        }
    }))
    for (g in salvo.platform.std.core.list.each(child.groups)) {
        salvo.std.core.list.addPlatform_(groups, GroupSpec(key = "${key}/${g.key}", kind = g.kind, required = g.required, heading = g.heading))
    }
    for (o in salvo.platform.std.core.list.each(child.opts)) {
        val group: String = (if ((o.group == null)) {
            key
        } else {
            val __narrowed__2_: String = o.group!!
            "${key}/${__narrowed__2_}"
        })
        salvo.std.core.list.addPlatform_(opts, OptSpec(field = o.field, short = o.short, takesValue = o.takesValue, repeats = o.repeats, required = o.required, help = o.help, defaultText = o.defaultText, choices = o.choices, group = group))
    }
    if ((((kind) == ("arm")) && salvo.std.core.list.isEmpty(child.opts))) {
        salvo.std.core.list.addPlatform_(opts, OptSpec(field = salvo.std.core.string.replacePlatform_(salvo.std.args.commandName(child.name), "-", "_"), short = null, takesValue = false, repeats = false, required = false, help = child.about, defaultText = null, choices = salvo.std.core.list.List(), group = key))
    }
}

fun addOne(groups: salvo.platform.std.core.list.MutList<GroupSpec>, key: String, required: Boolean, heading: String?) {
    salvo.std.core.list.addPlatform_(groups, GroupSpec(key = key, kind = "one", required = required, heading = heading))
}

fun anyGiven(found: Found, spec: Spec): Boolean {
    if (salvo.std.core.list.isEmpty(spec.opts)) {
        return salvo.std.args.given(found, salvo.std.core.string.replacePlatform_(salvo.std.args.commandName(spec.name), "-", "_"))
    }
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (salvo.std.args.given(found, o.field)) {
            return true
        }
    }
    return false
}

fun longName(field: String): String {
    return "--${salvo.std.core.string.replacePlatform_(field, "_", "-")}"
}

fun argName(field: String): String {
    return "<${salvo.std.core.string.replacePlatform_(field, "_", "-")}>"
}

fun commandName(typeName: String): String {
    var last: String = typeName
    val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(typeName, ".")
    if (!((cut == null))) {
        val cut__1_: kotlin.Pair<String, String> = cut!!
        val __destructured__2_: kotlin.Pair<String, String> = cut__1_
        val __unused__3_: String = __destructured__2_.first
        val tail: String = __destructured__2_.second
        last = tail
    }
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>(""))
    var first: Boolean = true
    for (c in salvo.platform.std.core.string.each(last)) {
        val lower: String = salvo.std.core.string.toLowerPlatform_("${c}")
        if ((!(first) && !(((lower) == ("${c}"))))) {
            salvo.std.core.string.appendPlatform_(out, "-")
        }
        salvo.std.core.string.appendPlatform_(out, lower)
        first = false
    }
    return out.toString()
}

data class Hit(
    val field: String,
    val value: String,
)

object __Codec_Hit_ : salvo.WireCodec<Hit> {
    override fun enc(v: Hit, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.field, out)
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): Hit = Hit(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Found(
    val hits: List<Hit>,
    val errors: List<ArgError>,
    val help: Boolean,
    val command: String? = null,
    val rest: List<String> = salvo.std.core.list.List(),
    val path: String = "",
)

object __Codec_Found_ : salvo.WireCodec<Found> {
    override fun enc(v: Found, out: salvo.WireOut) {
        salvo.ListCodec(__Codec_Hit_).enc(v.hits, out)
        salvo.ListCodec(salvo.unions.salvo_std_args_ArgErrorCodec()).enc(v.errors, out)
        salvo.BoolCodec.enc(v.help, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.command, out)
        salvo.ListCodec(salvo.StrCodec).enc(v.rest, out)
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): Found = Found(salvo.ListCodec(__Codec_Hit_).dec(inp), salvo.ListCodec(salvo.unions.salvo_std_args_ArgErrorCodec()).dec(inp), salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.ListCodec(salvo.StrCodec).dec(inp), salvo.StrCodec.dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun scan(spec: Spec, args: List<String>): Found {
    val tokens: List<salvo.std.args.lex.Token> = salvo.std.args.lex.lex(args)
    val hits: salvo.platform.std.core.list.MutList<Hit> = mutableListOf<Hit>()
    val errors: salvo.platform.std.core.list.MutList<ArgError> = mutableListOf<ArgError>()
    val words: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    var help: Boolean = false
    var command: String? = null
    var failedCommand: Boolean = false
    val rest: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val n: Int = salvo.std.core.list.sizePlatform_(tokens)
    var i: Int = 0
    while (true) {
        if (!((i < n))) {
            break
        }
        val t: salvo.std.args.lex.Token = kotlin.run {
            val __pick1_: salvo.std.args.lex.Token? = salvo.std.core.list.getPlatform_(tokens, i)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: salvo.std.args.lex.Token = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.args:721:40")
                }
            }
        }
        i = (i + 1)
        when {
            (t is salvo.std.args.lex.Token.EndToken) -> {
                val t__2_: salvo.std.args.lex.EndToken = ((t as salvo.std.args.lex.Token.EndToken).value as salvo.std.args.lex.EndToken)
            }
            (t is salvo.std.args.lex.Token.WordToken) -> {
                val tWordtoken: salvo.std.args.lex.WordToken = ((t as salvo.std.args.lex.Token.WordToken).value as salvo.std.args.lex.WordToken)
                if (((!(salvo.std.core.list.isEmpty(spec.commands)) && (command == null)) && !(failedCommand))) {
                    if (salvo.std.args.hasCommand(spec, tWordtoken.value)) {
                        command = tWordtoken.value
                        while (true) {
                            if (!((i < n))) {
                                break
                            }
                            salvo.std.core.list.addPlatform_(rest, kotlin.run {
                                val __pick2_: String? = salvo.std.core.list.getPlatform_(args, i)
                                when {
                                    (__pick2_ != null) -> {
                                        val __pick2__3_: String = __pick2_!!
                                        __pick2__3_
                                    }
                                    else -> {
                                        throw AssertionError("salvo: unreachable at std.args:732:60")
                                    }
                                }
                            })
                            i = (i + 1)
                        }
                    } else {
                        salvo.std.core.list.addPlatform_(errors, ArgError.UnknownCommand(UnknownCommand(name = tWordtoken.value)))
                        failedCommand = true
                        i = n
                    }
                } else {
                    salvo.std.core.list.addPlatform_(words, tWordtoken.value)
                }
            }
            (t is salvo.std.args.lex.Token.LongToken) -> {
                val tLongtoken: salvo.std.args.lex.LongToken = ((t as salvo.std.args.lex.Token.LongToken).value as salvo.std.args.lex.LongToken)
                if (((tLongtoken.name) == ("help"))) {
                    help = true
                } else {
                    val o: OptSpec? = salvo.std.args.longOpt(spec, tLongtoken.name)
                    if ((o == null)) {
                        salvo.std.core.list.addPlatform_(errors, ArgError.UnknownOption(UnknownOption(option = "--${tLongtoken.name}")))
                    } else {
                        val o__4_: OptSpec = o!!
                        val flag: String = salvo.std.args.longName(o__4_.field)
                        val attached: String? = tLongtoken.value
                        if ((!(o__4_.takesValue) && (attached == null))) {
                            salvo.std.core.list.addPlatform_(hits, Hit(field = o__4_.field, value = ""))
                        } else if (!(o__4_.takesValue)) {
                            salvo.std.core.list.addPlatform_(errors, ArgError.Invalid(Invalid(what = flag, value = when {
                                (attached != null) -> {
                                    val attached__5_: String = attached!!
                                    attached__5_
                                }
                                else -> {
                                    ""
                                }
                            }, reason = "the option takes no value")))
                        } else if (!((attached == null))) {
                            val attached__6_: String = attached!!
                            salvo.std.core.list.addPlatform_(hits, Hit(field = o__4_.field, value = attached__6_))
                        } else {
                            val v: String? = salvo.std.args.wordAt(tokens, i)
                            if ((v == null)) {
                                salvo.std.core.list.addPlatform_(errors, ArgError.MissingValue(MissingValue(option = flag)))
                            } else {
                                val v__7_: String = v!!
                                salvo.std.core.list.addPlatform_(hits, Hit(field = o__4_.field, value = v__7_))
                                i = (i + 1)
                            }
                        }
                    }
                }
            }
            (t is salvo.std.args.lex.Token.ShortToken) -> {
                val tShorttoken: salvo.std.args.lex.ShortToken = ((t as salvo.std.args.lex.Token.ShortToken).value as salvo.std.args.lex.ShortToken)
                val letters: String = tShorttoken.letters
                var k: Int = 0
                val len: Int = salvo.std.core.string.sizePlatform_(letters)
                while (true) {
                    if (!((k < len))) {
                        break
                    }
                    val c: Char = kotlin.run {
                        val __pick3_: Char? = salvo.std.core.string.charAtPlatform_(letters, k)
                        when {
                            (__pick3_ != null) -> {
                                val __pick3__8_: Char = __pick3_!!
                                __pick3__8_
                            }
                            else -> {
                                throw AssertionError("salvo: unreachable at std.args:785:52")
                            }
                        }
                    }
                    k = (k + 1)
                    if ((c == 'h')) {
                        help = true
                    } else {
                        val o: OptSpec? = salvo.std.args.shortOpt(spec, c)
                        if ((o == null)) {
                            salvo.std.core.list.addPlatform_(errors, ArgError.UnknownOption(UnknownOption(option = "-${c}")))
                        } else {
                            val o__9_: OptSpec = o!!
                            if (!(o__9_.takesValue)) {
                                val o__10_: OptSpec = o!!
                                salvo.std.core.list.addPlatform_(hits, Hit(field = o__10_.field, value = ""))
                            } else {
                                if ((k < len)) {
                                    val o__11_: OptSpec = o!!
                                    salvo.std.core.list.addPlatform_(hits, Hit(field = o__11_.field, value = kotlin.run {
                                        val __pick4_: String? = salvo.std.core.string.substrPlatform_(letters, k, len)
                                        when {
                                            (__pick4_ != null) -> {
                                                val __pick4__12_: String = __pick4_!!
                                                __pick4__12_
                                            }
                                            else -> {
                                                throw AssertionError("salvo: unreachable at std.args:803:104")
                                            }
                                        }
                                    }))
                                    k = len
                                } else {
                                    val v: String? = salvo.std.args.wordAt(tokens, i)
                                    if ((v == null)) {
                                        salvo.std.core.list.addPlatform_(errors, ArgError.MissingValue(MissingValue(option = "-${c}")))
                                    } else {
                                        val o__13_: OptSpec = o!!
                                        val v__14_: String = v!!
                                        salvo.std.core.list.addPlatform_(hits, Hit(field = o__13_.field, value = v__14_))
                                        i = (i + 1)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:723:9"))
            }
        }
    }
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        val flag: String = salvo.std.args.longName(o.field)
        var count: Int = 0
        for (h in salvo.platform.std.core.list.each(hits)) {
            if (((h.field) == (o.field))) {
                count = (count + 1)
                if ((!(salvo.std.core.list.isEmpty(o.choices)) && !(salvo.std.core.list.contains(o.choices, h.value, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })))) {
                    salvo.std.core.list.addPlatform_(errors, ArgError.Invalid(Invalid(what = flag, value = h.value, reason = "expected one of ${salvo.std.core.string.joinPlatform_(o.choices, ", ")}")))
                }
            }
        }
        if (((count > 1) && !(o.repeats))) {
            salvo.std.core.list.addPlatform_(errors, ArgError.Repeated(Repeated(option = flag)))
        }
        if (((count == 0) && o.required)) {
            val why: String? = salvo.std.args.unmetGroup(spec, hits, o.group)
            if ((why != null)) {
                val why__15_: String = why!!
                salvo.std.core.list.addPlatform_(errors, ArgError.Requires(Requires(option = why__15_, needs = flag)))
            } else if (salvo.std.args.live(spec, hits, o.group)) {
                salvo.std.core.list.addPlatform_(errors, ArgError.Missing(Missing(what = flag)))
            } else {
            }
        }
    }
    for (g in salvo.platform.std.core.list.each(spec.groups)) {
        if ((((g.kind) == ("one")) && salvo.std.args.live(spec, hits, g.key))) {
            var first: String? = null
            val names: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
            for (a in salvo.platform.std.core.list.each(spec.groups)) {
                if ((((a.kind) == ("arm")) && salvo.std.args.parentIs(a.key, g.key))) {
                    salvo.std.core.list.addPlatform_(names, salvo.std.args.firstOption(spec, a.key))
                    val here: String? = salvo.std.args.givenIn(spec, hits, a.key)
                    if (!((here == null))) {
                        if ((first == null)) {
                            val here__16_: String = here!!
                            first = here__16_
                        } else {
                            val here__17_: String = here!!
                            val first__18_: String = first!!
                            salvo.std.core.list.addPlatform_(errors, ArgError.Conflict(Conflict(option = here__17_, other = first__18_)))
                        }
                    }
                }
            }
            if (((first == null) && g.required)) {
                salvo.std.core.list.addPlatform_(errors, ArgError.MissingOne(MissingOne(options = names)))
            }
        }
    }
    var w: Int = 0
    val nw: Int = salvo.std.core.list.sizePlatform_(words)
    for (a in salvo.platform.std.core.list.each(spec.args)) {
        if (a.many) {
            if (((w == nw) && a.required)) {
                salvo.std.core.list.addPlatform_(errors, ArgError.Missing(Missing(what = salvo.std.args.argName(a.field))))
            }
            while (true) {
                if (!((w < nw))) {
                    break
                }
                salvo.std.core.list.addPlatform_(hits, Hit(field = a.field, value = kotlin.run {
                    val __pick5_: String? = salvo.std.core.list.getPlatform_(words, w)
                    when {
                        (__pick5_ != null) -> {
                            val __pick5__19_: String = __pick5_!!
                            __pick5__19_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.args:891:84")
                        }
                    }
                }))
                w = (w + 1)
            }
        } else {
            if ((w < nw)) {
                salvo.std.core.list.addPlatform_(hits, Hit(field = a.field, value = kotlin.run {
                    val __pick6_: String? = salvo.std.core.list.getPlatform_(words, w)
                    when {
                        (__pick6_ != null) -> {
                            val __pick6__20_: String = __pick6_!!
                            __pick6__20_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.args:897:88")
                        }
                    }
                }))
                w = (w + 1)
            } else if (a.required) {
                salvo.std.core.list.addPlatform_(errors, ArgError.Missing(Missing(what = salvo.std.args.argName(a.field))))
            } else {
            }
        }
    }
    while (true) {
        if (!((w < nw))) {
            break
        }
        salvo.std.core.list.addPlatform_(errors, ArgError.Unexpected(Unexpected(value = kotlin.run {
            val __pick7_: String? = salvo.std.core.list.getPlatform_(words, w)
            when {
                (__pick7_ != null) -> {
                    val __pick7__21_: String = __pick7_!!
                    __pick7__21_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.args:908:63")
                }
            }
        })))
        w = (w + 1)
    }
    if ((((!(salvo.std.core.list.isEmpty(spec.commands)) && (command == null)) && !(failedCommand)) && spec.commandRequired)) {
        salvo.std.core.list.addPlatform_(errors, ArgError.Missing(Missing(what = "<command>")))
    }
    return Found(hits = hits, errors = errors, help = help, command = command, rest = rest, path = spec.name)
}

fun parentKey(key: String): String? {
    val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(key, "/")
    if ((cut == null)) {
        return null
    }
    val cut__1_: kotlin.Pair<String, String> = cut!!
    val __destructured__2_: kotlin.Pair<String, String> = cut__1_
    val parent: String = __destructured__2_.first
    val __unused__3_: String = __destructured__2_.second
    return parent
}

fun parentIs(key: String, parent: String): Boolean {
    val p: String? = salvo.std.args.parentKey(key)
    if ((p == null)) {
        return false
    }
    val p__1_: String = p!!
    return ((p__1_) == (parent))
}

fun inGroup(group: String?, key: String): Boolean {
    if ((group == null)) {
        return false
    }
    val group__1_: String = group!!
    return ((group__1_) == (key))
}

fun givenIn(spec: Spec, hits: List<Hit>, key: String): String? {
    for (h in salvo.platform.std.core.list.each(hits)) {
        for (o in salvo.platform.std.core.list.each(spec.opts)) {
            if ((((o.field) == (h.field)) && !((o.group == null)))) {
                val __narrowed__1_: String = o.group!!
                val g: String = __narrowed__1_
                if ((((g) == (key)) || salvo.std.core.string.startsWithPlatform_(g, "${key}/"))) {
                    return salvo.std.args.longName(o.field)
                }
            }
        }
    }
    return null
}

fun firstOption(spec: Spec, key: String): String {
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if ((o.required && salvo.std.args.inGroup(o.group, key))) {
            return salvo.std.args.longName(o.field)
        }
    }
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (salvo.std.args.inGroup(o.group, key)) {
            return salvo.std.args.longName(o.field)
        }
    }
    return key
}

fun live(spec: Spec, hits: List<Hit>, key: String?): Boolean {
    var k: String? = key
    while (true) {
        if (!(!((k == null)))) {
            break
        }
        val k__1_: String = k!!
        val here: String = k__1_
        for (g in salvo.platform.std.core.list.each(spec.groups)) {
            if (((((g.key) == (here)) && (((g.kind) == ("together")) || ((g.kind) == ("arm")))) && (salvo.std.args.givenIn(spec, hits, here) == null))) {
                return false
            }
        }
        k = salvo.std.args.parentKey(here)
    }
    return true
}

fun unmetGroup(spec: Spec, hits: List<Hit>, key: String?): String? {
    var k: String? = key
    while (true) {
        if (!(!((k == null)))) {
            break
        }
        val k__1_: String = k!!
        val here: String = k__1_
        for (g in salvo.platform.std.core.list.each(spec.groups)) {
            if ((((g.key) == (here)) && (((g.kind) == ("together")) || ((g.kind) == ("arm"))))) {
                val why: String? = salvo.std.args.givenIn(spec, hits, here)
                if ((!((why == null)) && salvo.std.args.live(spec, hits, salvo.std.args.parentKey(here)))) {
                    val why__2_: String = why!!
                    return why__2_
                }
                return null
            }
        }
        k = salvo.std.args.parentKey(here)
    }
    return null
}

fun hasCommand(spec: Spec, name: String): Boolean {
    for (c in salvo.platform.std.core.list.each(spec.commands)) {
        if (((c.name) == (name))) {
            return true
        }
    }
    return false
}

fun isCommand(found: Found, name: String): Boolean {
    val c: String? = found.command
    if ((c == null)) {
        return false
    }
    val c__1_: String = c!!
    return ((c__1_) == (name))
}

fun longOpt(spec: Spec, name: String): OptSpec? {
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (((salvo.std.args.longName(o.field)) == ("--${name}"))) {
            return o
        }
    }
    return null
}

fun shortOpt(spec: Spec, c: Char): OptSpec? {
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (kotlin.run {
            val __cmp__1_: Char? = o.short
            (if ((__cmp__1_ != null)) {
                val __arm__2_: Char = __cmp__1_!!
                (__arm__2_ == c)
            } else {
                false
            })
        }) {
            return o
        }
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun wordAt(tokens: List<salvo.std.args.lex.Token>, i: Int): String? {
    val t: salvo.std.args.lex.Token? = salvo.std.core.list.getPlatform_(tokens, i)
    if ((t == null)) {
        return null
    }
    val t__1_: salvo.std.args.lex.Token = t!!
    val w: salvo.std.args.lex.Token = t__1_
    if ((w is salvo.std.args.lex.Token.WordToken)) {
        val wWordtoken: salvo.std.args.lex.WordToken = ((w as salvo.std.args.lex.Token.WordToken).value as salvo.std.args.lex.WordToken)
        return wWordtoken.value
    }
    return null
}

fun given(found: Found, field: String): Boolean {
    for (h in salvo.platform.std.core.list.each(found.hits)) {
        if (((h.field) == (field))) {
            return true
        }
    }
    return false
}

fun valueOf(found: Found, field: String): String? {
    for (h in salvo.platform.std.core.list.each(found.hits)) {
        if (((h.field) == (field))) {
            return h.value
        }
    }
    return null
}

fun valuesOf(found: Found, field: String): List<String> {
    val out: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (h in salvo.platform.std.core.list.each(found.hits)) {
        if (((h.field) == (field))) {
            salvo.std.core.list.addPlatform_(out, h.value)
        }
    }
    return out
}

fun usage(spec: Spec): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("Usage: ${spec.name}"))
    if (!(salvo.std.core.list.isEmpty(spec.opts))) {
        salvo.std.core.string.appendPlatform_(out, " [OPTIONS]")
    }
    val none: List<Hit> = salvo.std.core.list.List()
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if ((o.required && salvo.std.args.live(spec, none, o.group))) {
            salvo.std.core.string.appendPlatform_(out, " ${salvo.std.args.longName(o.field)} <${salvo.std.args.valueName(o.field)}>")
        }
    }
    for (a in salvo.platform.std.core.list.each(spec.args)) {
        val name: String = salvo.std.args.argName(a.field)
        val shown: String = (if (a.many) {
            "${name}..."
        } else {
            name
        })
        salvo.std.core.string.appendPlatform_(out, (if (a.required) {
            " ${shown}"
        } else {
            " [${shown}]"
        }))
    }
    if (!(salvo.std.core.list.isEmpty(spec.commands))) {
        salvo.std.core.string.appendPlatform_(out, (if (spec.commandRequired) {
            " <COMMAND>"
        } else {
            " [COMMAND]"
        }))
    }
    return out.toString()
}

fun valueName(field: String): String {
    return salvo.std.core.string.toUpperPlatform_(salvo.std.core.string.replacePlatform_(field, "_", "-"))
}

fun helpText(spec: Spec): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>(""))
    if (!((spec.about == null))) {
        val __narrowed__1_: String = spec.about!!
        salvo.std.core.string.appendPlatform_(out, "${__narrowed__1_}\n\n")
    }
    salvo.std.core.string.appendPlatform_(out, "${salvo.std.args.usage(spec)}\n")
    val lefts: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val rights: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (a in salvo.platform.std.core.list.each(spec.args)) {
        salvo.std.core.list.addPlatform_(lefts, (if (a.many) {
            "${salvo.std.args.argName(a.field)}..."
        } else {
            salvo.std.args.argName(a.field)
        }))
        salvo.std.core.list.addPlatform_(rights, salvo.std.args.oneLine(a.help))
    }
    val nargs: Int = salvo.std.core.list.sizePlatform_(lefts)
    for (c in salvo.platform.std.core.list.each(spec.commands)) {
        salvo.std.core.list.addPlatform_(lefts, c.name)
        salvo.std.core.list.addPlatform_(rights, salvo.std.args.oneLine(c.about))
    }
    val ncommands: Int = (salvo.std.core.list.sizePlatform_(lefts) - nargs)
    val sections: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val sectionOf: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        val heading: String = salvo.std.args.section(spec, o.group)
        if ((!(((heading) == (""))) && !(salvo.std.core.list.contains(sections, heading, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })))) {
            salvo.std.core.list.addPlatform_(sections, heading)
        }
        salvo.std.core.list.addPlatform_(sectionOf, heading)
    }
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        val left: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>((if ((o.short == null)) {
            "    "
        } else {
            val __narrowed__2_: Char = o.short!!
            "-${__narrowed__2_}, "
        })))
        salvo.std.core.string.appendPlatform_(left, salvo.std.args.longName(o.field))
        if (o.takesValue) {
            salvo.std.core.string.appendPlatform_(left, " <${salvo.std.args.valueName(o.field)}>")
        }
        salvo.std.core.list.addPlatform_(lefts, StringBuilder(left).toString())
        val right: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>(salvo.std.args.oneLine(o.help)))
        if (!(salvo.std.core.list.isEmpty(o.choices))) {
            salvo.std.core.string.appendPlatform_(right, " [possible values: ${salvo.std.core.string.joinPlatform_(o.choices, ", ")}]")
        }
        if (!((o.defaultText == null))) {
            val __narrowed__3_: String = o.defaultText!!
            salvo.std.core.string.appendPlatform_(right, " [default: ${__narrowed__3_}]")
        }
        salvo.std.core.list.addPlatform_(rights, salvo.std.core.string.trimPlatform_(right.toString()))
    }
    salvo.std.core.list.addPlatform_(lefts, "-h, --help")
    salvo.std.core.list.addPlatform_(rights, "Print help")
    var width: Int = 0
    for (l in salvo.platform.std.core.list.each(lefts)) {
        if ((salvo.std.core.string.sizePlatform_(l) > width)) {
            width = salvo.std.core.string.sizePlatform_(l)
        }
    }
    val helpRow: Int = (salvo.std.core.list.sizePlatform_(lefts) - 1)
    val rows: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    if ((nargs > 0)) {
        salvo.std.core.string.appendPlatform_(out, "\nArguments:\n")
        var i: Int = 0
        while (true) {
            if (!((i < nargs))) {
                break
            }
            salvo.std.core.list.addPlatform_(rows, i)
            i = (i + 1)
        }
        salvo.std.args.helpRows(out, lefts, rights, rows, width)
    }
    if ((ncommands > 0)) {
        salvo.std.core.string.appendPlatform_(out, "\nCommands:\n")
        val commands: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
        var c: Int = 0
        while (true) {
            if (!((c < ncommands))) {
                break
            }
            salvo.std.core.list.addPlatform_(commands, (nargs + c))
            c = (c + 1)
        }
        salvo.std.args.helpRows(out, lefts, rights, commands, width)
    }
    val firstOpt: Int = (nargs + ncommands)
    val mine: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    var k: Int = 0
    for (s in salvo.platform.std.core.list.each(sectionOf)) {
        if (((s) == (""))) {
            salvo.std.core.list.addPlatform_(mine, (firstOpt + k))
        }
        k = (k + 1)
    }
    salvo.std.core.list.addPlatform_(mine, helpRow)
    salvo.std.core.string.appendPlatform_(out, "\nOptions:\n")
    salvo.std.args.helpRows(out, lefts, rights, mine, width)
    for (heading in salvo.platform.std.core.list.each(sections)) {
        val these: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
        var j: Int = 0
        for (s in salvo.platform.std.core.list.each(sectionOf)) {
            if (((s) == (heading))) {
                salvo.std.core.list.addPlatform_(these, (firstOpt + j))
            }
            j = (j + 1)
        }
        salvo.std.core.string.appendPlatform_(out, "\n${heading}:\n")
        salvo.std.args.helpRows(out, lefts, rights, these, width)
    }
    return out.toString()
}

fun oneLine(text: String?): String {
    if ((text == null)) {
        return ""
    }
    val text__1_: String = text!!
    return salvo.std.core.string.replacePlatform_(text__1_, "\n", " ")
}

fun helpRows(out: salvo.platform.std.core.string.MutStr, lefts: List<String>, rights: List<String>, rows: List<Int>, width: Int) {
    for (i in salvo.platform.std.core.list.each(rows)) {
        val l: String = kotlin.run {
            val __pick8_: String? = salvo.std.core.list.getPlatform_(lefts, i)
            when {
                (__pick8_ != null) -> {
                    val __pick8__1_: String = __pick8_!!
                    __pick8__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.args:1346:34")
                }
            }
        }
        val r: String = kotlin.run {
            val __pick9_: String? = salvo.std.core.list.getPlatform_(rights, i)
            when {
                (__pick9_ != null) -> {
                    val __pick9__2_: String = __pick9_!!
                    __pick9__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.args:1347:35")
                }
            }
        }
        if (salvo.std.core.string.isEmpty(r)) {
            salvo.std.core.string.appendPlatform_(out, "  ${l}\n")
        } else {
            salvo.std.core.string.appendPlatform_(out, "  ${l}${salvo.std.core.string.repeat(" ", (width - salvo.std.core.string.sizePlatform_(l)))}  ${r}\n")
        }
    }
}

fun section(spec: Spec, group: String?): String {
    if ((group == null)) {
        return ""
    }
    val group__1_: String = group!!
    var top: String = group__1_
    val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitOnce(top, "/")
    if (!((cut == null))) {
        val cut__2_: kotlin.Pair<String, String> = cut!!
        val __destructured__3_: kotlin.Pair<String, String> = cut__2_
        val head: String = __destructured__3_.first
        val __unused__4_: String = __destructured__3_.second
        top = head
    }
    for (g in salvo.platform.std.core.list.each(spec.groups)) {
        if ((((g.key) == (top)) && !((g.heading == null)))) {
            val __narrowed__5_: String = g.heading!!
            return salvo.std.core.string.trimSuffixPlatform_(salvo.std.args.oneLine(__narrowed__5_), ".")
        }
    }
    return ""
}

fun<T> parseArgs(args: List<String>, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): salvo.std.core.result.Result<T, List<ArgError>> {
    return salvo.std.args.parseNamed(args, null, argSpec, fromFound)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> parseNamed(args: List<String>, prefix: String?, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): salvo.std.core.result.Result<T, List<ArgError>> {
    val base: Spec = argSpec()
    salvo.std.args.checkSpec(base)
    val spec: Spec = (if ((prefix == null)) {
        base
    } else {
        val prefix__1_: String = prefix!!
        kotlin.run {
            val __part__2_: String = "${prefix__1_} ${base.name}"
            val __spread__3_: Spec = base
            Spec(name = __part__2_, about = __spread__3_.about, opts = __spread__3_.opts, args = __spread__3_.args, groups = __spread__3_.groups, commands = __spread__3_.commands, commandRequired = __spread__3_.commandRequired, commandFields = __spread__3_.commandFields)
        }
    })
    val found: Found = salvo.std.args.scan(spec, args)
    if (found.help) {
        val help: ArgError = ArgError.HelpRequested(HelpRequested(text = salvo.std.args.helpText(spec)))
        return salvo.std.core.result.Result.Err<T, List<ArgError>>(salvo.std.core.list.List__T_TArray_(help, mutableListOf<ArgError>()))
    }
    val r: salvo.std.core.result.Result<T, List<ArgError>> = fromFound(found)
    if ((r is salvo.std.core.result.Result.Err<*, *>)) {
        val rErr: List<ArgError> = ((r as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
        for (e in salvo.platform.std.core.list.each(rErr)) {
            val one: ArgError = e
            if ((one is ArgError.HelpRequested)) {
                val one__4_: HelpRequested = ((one as ArgError.HelpRequested).value as HelpRequested)
                val help: ArgError = e
                return salvo.std.core.result.Result.Err<T, List<ArgError>>(salvo.std.core.list.List__T_TArray_(help, mutableListOf<ArgError>()))
            }
        }
    }
    return r
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> argsOrExit(console_: salvo.std.core.console.Console, process_: salvo.std.process.Process, args: List<String>, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): T {
    val parsed: salvo.std.core.result.Result<T, List<ArgError>> = salvo.std.args.parseArgs(args, argSpec, fromFound)
    return when {
        (parsed is salvo.std.core.result.Result.Ok<*, *>) -> {
            val parsedOk: T = ((parsed as salvo.std.core.result.Result.Ok<*, *>).value as T)
            return parsedOk
        }
        (parsed is salvo.std.core.result.Result.Err<*, *>) -> {
            val parsedErr: List<ArgError> = ((parsed as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
            salvo.std.args.exitWith(console_, process_, parsedErr, argSpec, fromFound)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:1724:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, V> parseValid(args: List<String>, validate: (T) -> V, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): salvo.std.core.result.Result<V, List<ArgError>> {
    val parsed: salvo.std.core.result.Result<T, List<ArgError>> = salvo.std.args.parseArgs(args, argSpec, fromFound)
    return when {
        (parsed is salvo.std.core.result.Result.Err<*, *>) -> {
            val parsed__1_: List<ArgError> = ((parsed as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
            return salvo.std.core.result.Result.Err<V, List<ArgError>>(parsed__1_)
        }
        (parsed is salvo.std.core.result.Result.Ok<*, *>) -> {
            val parsedOk2: T = ((parsed as salvo.std.core.result.Result.Ok<*, *>).value as T)
            val checked: salvo.std.core.result.Result<V, ArgError> = try {
                salvo.std.core.result.Result.Ok<V, ArgError>(validate(parsedOk2))
            } catch (__signal_: salvo.ThrowSignal) {
                when (__signal_.tag) {
                    "UnknownOption" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.UnknownOption(__signal_.payload as UnknownOption))
                    "MissingValue" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.MissingValue(__signal_.payload as MissingValue))
                    "Missing" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Missing(__signal_.payload as Missing))
                    "Invalid" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Invalid(__signal_.payload as Invalid))
                    "Unexpected" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Unexpected(__signal_.payload as Unexpected))
                    "Repeated" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Repeated(__signal_.payload as Repeated))
                    "Requires" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Requires(__signal_.payload as Requires))
                    "Conflict" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.Conflict(__signal_.payload as Conflict))
                    "MissingOne" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.MissingOne(__signal_.payload as MissingOne))
                    "UnknownCommand" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.UnknownCommand(__signal_.payload as UnknownCommand))
                    "HelpRequested" -> salvo.std.core.result.Result.Err<V, ArgError>(ArgError.HelpRequested(__signal_.payload as HelpRequested))
                    "UnknownOption | MissingValue | Missing | Invalid | Unexpected | Repeated | Requires | Conflict | MissingOne | UnknownCommand | HelpRequested" -> salvo.std.core.result.Result.Err<V, ArgError>(__signal_.payload as ArgError)
                    else -> throw __signal_
                }
            }
            when {
                (checked is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val checkedOk: V = ((checked as salvo.std.core.result.Result.Ok<*, *>).value as V)
                    return salvo.std.core.result.Result.Ok<V, List<ArgError>>(checkedOk)
                }
                (checked is salvo.std.core.result.Result.Err<*, *>) -> {
                    val checkedErr: ArgError = ((checked as salvo.std.core.result.Result.Err<*, *>).value as ArgError)
                    val e: ArgError = checkedErr
                    return salvo.std.core.result.Result.Err<V, List<ArgError>>(salvo.std.core.list.List__T_TArray_(e, mutableListOf<ArgError>()))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:1804:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:1796:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, V> validArgsOrExit(console_: salvo.std.core.console.Console, process_: salvo.std.process.Process, args: List<String>, validate: (T) -> V, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): V {
    val parsed: salvo.std.core.result.Result<V, List<ArgError>> = salvo.std.args.parseValid(args, validate, argSpec, fromFound)
    return when {
        (parsed is salvo.std.core.result.Result.Ok<*, *>) -> {
            val parsedOk3: V = ((parsed as salvo.std.core.result.Result.Ok<*, *>).value as V)
            return parsedOk3
        }
        (parsed is salvo.std.core.result.Result.Err<*, *>) -> {
            val parsedErr2: List<ArgError> = ((parsed as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
            salvo.std.args.exitWith(console_, process_, parsedErr2, argSpec, fromFound)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:1861:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> exitWith(console_: salvo.std.core.console.Console, process_: salvo.std.process.Process, errors: List<ArgError>, argSpec: () -> Spec, fromFound: (Found) -> salvo.std.core.result.Result<T, List<ArgError>>): Nothing {
    for (e in salvo.platform.std.core.list.each(errors)) {
        val one: ArgError = e
        if ((one is ArgError.HelpRequested)) {
            val oneHelprequested: HelpRequested = ((one as ArgError.HelpRequested).value as HelpRequested)
            console_.print(oneHelprequested.text)
            process_.exit(0)
        }
    }
    for (e in salvo.platform.std.core.list.each(errors)) {
        console_.printerr("error: ${salvo.std.args.message(e)}\n")
    }
    val spec: Spec = argSpec()
    console_.printerr("\n${salvo.std.args.usage(spec)}\n\nFor more information, try '--help'.\n")
    return process_.exit(2)
}

fun checkSpec(spec: Spec) {
    val shorts: salvo.platform.std.core.list.MutList<Char> = mutableListOf<Char>()
    val fields: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (salvo.std.core.list.contains(fields, o.field, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            throw AssertionError(("salvo: " + ("two options of `${spec.name}` are spelled `${salvo.std.args.longName(o.field)}`") + " at std.args:1903:13"))
        }
        salvo.std.core.list.addPlatform_(fields, o.field)
        if (((o.field) == ("help"))) {
            throw AssertionError(("salvo: " + ("`--help` is the parser's own: name the field of `${spec.name}` something else") + " at std.args:1907:13"))
        }
        val s: Char? = o.short
        if (!((s == null))) {
            val s__1_: Char = s!!
            if ((s__1_ == 'h')) {
                throw AssertionError(("salvo: " + ("`Short('h')` on `${o.field}` takes help's short name") + " at std.args:1912:17"))
            }
            val s__2_: Char = s!!
            if (salvo.std.core.list.contains(shorts, s__2_, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
                throw AssertionError(("salvo: " + ("two options of `${spec.name}` have the short name `-${s__2_}`") + " at std.args:1915:17"))
            }
            val s__3_: Char = s!!
            salvo.std.core.list.addPlatform_(shorts, s__3_)
        }
    }
    for (g in salvo.platform.std.core.list.each(spec.groups)) {
        if (((g.kind) == ("arm"))) {
            var count: Int = 0
            var required: Boolean = false
            for (o in salvo.platform.std.core.list.each(spec.opts)) {
                if (salvo.std.args.inGroup(o.group, g.key)) {
                    count = (count + 1)
                    required = (required || o.required)
                }
            }
            if ((((count > 0) && !(required)) && !(((count == 1) && !(salvo.std.args.optTakesValue(spec, g.key)))))) {
                throw AssertionError(("salvo: " + ("every option of `${g.key}` is optional, so nothing chooses that arm: make one required") + " at std.args:1933:17"))
            }
        }
    }
    if ((!(salvo.std.core.list.isEmpty(spec.commands)) && !(salvo.std.core.list.isEmpty(spec.args)))) {
        throw AssertionError(("salvo: " + ("`${spec.name}` takes a sub-command and positionals: whether a word is one or the other would depend on its spelling") + " at std.args:1939:9"))
    }
    if ((spec.commandFields > 1)) {
        throw AssertionError(("salvo: " + ("`${spec.name}` has more than one `Subcommand` field") + " at std.args:1942:9"))
    }
    val names: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (c in salvo.platform.std.core.list.each(spec.commands)) {
        if (salvo.std.core.list.contains(names, c.name, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            throw AssertionError(("salvo: " + ("two sub-commands of `${spec.name}` are named `${c.name}`") + " at std.args:1947:13"))
        }
        salvo.std.core.list.addPlatform_(names, c.name)
    }
    var optional: Boolean = false
    var many: Boolean = false
    for (a in salvo.platform.std.core.list.each(spec.args)) {
        if (many) {
            throw AssertionError(("salvo: " + ("positional `${a.field}` follows one that takes every remaining word") + " at std.args:1955:13"))
        }
        if ((a.required && optional)) {
            throw AssertionError(("salvo: " + ("required positional `${a.field}` follows an optional one") + " at std.args:1958:13"))
        }
        optional = (optional || !(a.required))
        many = a.many
    }
}

fun optTakesValue(spec: Spec, key: String): Boolean {
    for (o in salvo.platform.std.core.list.each(spec.opts)) {
        if (salvo.std.args.inGroup(o.group, key)) {
            return o.takesValue
        }
    }
    return true
}

fun<Q> eval(f: () -> Q): Q {
    return f()
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<B, Q> readValue(found: Found, field: String, default: Q?, refine: (B) -> Q?, fromStr: (String) -> B?): Q {
    val s: String? = salvo.std.args.valueOf(found, field)
    if (!((s == null))) {
        val s__1_: String = s!!
        val v: B? = fromStr(s__1_)
        if (!((v == null))) {
            val v__2_: B = (salvo.unsome((v as Any?)!!) as B)
            val q: Q? = refine(v__2_)
            if (!((q == null))) {
                val q__3_: Q = (salvo.unsome((q as Any?)!!) as Q)
                return q__3_
            }
        }
        throw AssertionError(("salvo: " + ("`${field}`'s value was checked") + " at std.args:1999:9"))
    }
    if (!((default == null))) {
        val default__4_: Q = (salvo.unsome((default as Any?)!!) as Q)
        return default__4_
    }
    return throw AssertionError(("salvo: " + ("`${field}` was checked as required") + " at std.args:2004:5"))
}

fun<E> readOptional(found: Found, field: String, fromStr: (String) -> E?): E? {
    val s: String? = salvo.std.args.valueOf(found, field)
    if ((s == null)) {
        return null
    }
    val s__1_: String = s!!
    return fromStr(s__1_)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<E> readAll(found: Found, field: String, fromStr: (String) -> E?): List<E> {
    val out: salvo.platform.std.core.list.MutList<E> = mutableListOf<E>()
    for (s in salvo.platform.std.core.list.each(salvo.std.args.valuesOf(found, field))) {
        val v: E? = fromStr(s)
        if (!((v == null))) {
            val v__1_: E = (salvo.unsome((v as Any?)!!) as E)
            salvo.std.core.list.addPlatform_(out, v__1_)
        }
    }
    return out
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<B> checkValue(errors: salvo.platform.std.core.list.MutList<ArgError>, found: Found, field: String, shown: String, what: String, test: (B) -> String?, fromStr: (String) -> B?) {
    for (s in salvo.platform.std.core.list.each(salvo.std.args.valuesOf(found, field))) {
        val v: B? = fromStr(s)
        if ((v == null)) {
            salvo.std.core.list.addPlatform_(errors, ArgError.Invalid(Invalid(what = shown, value = s, reason = "expected ${what}")))
        } else {
            val v__1_: B = (salvo.unsome((v as Any?)!!) as B)
            val why: String? = test(v__1_)
            if (!((why == null))) {
                val why__2_: String = why!!
                salvo.std.core.list.addPlatform_(errors, ArgError.Invalid(Invalid(what = shown, value = s, reason = why__2_)))
            }
        }
    }
}

fun shownName(field: String, positional: Boolean): String {
    if (positional) {
        return salvo.std.args.argName(field)
    }
    return salvo.std.args.longName(field)
}

fun literalText(name: String): String {
    return salvo.std.core.string.trimSuffixPlatform_(salvo.std.core.string.trimPrefixPlatform_(name, "\""), "\"")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<C> groupErrors(errors: salvo.platform.std.core.list.MutList<ArgError>, r: salvo.std.core.result.Result<C, List<ArgError>>, skip: Int) {
    if ((r is salvo.std.core.result.Result.Err<*, *>)) {
        val rErr2: List<ArgError> = ((r as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
        var i: Int = 0
        for (e in salvo.platform.std.core.list.each(rErr2)) {
            if ((i >= skip)) {
                salvo.std.core.list.addPlatform_(errors, e)
            }
            i = (i + 1)
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<C> built(r: salvo.std.core.result.Result<C, List<ArgError>>): C {
    return when {
        (r is salvo.std.core.result.Result.Ok<*, *>) -> {
            val rOk: C = ((r as salvo.std.core.result.Result.Ok<*, *>).value as C)
            return rOk
        }
        (r is salvo.std.core.result.Result.Err<*, *>) -> {
            val r__1_: List<ArgError> = ((r as salvo.std.core.result.Result.Err<*, *>).value as List<ArgError>)
            throw AssertionError(("salvo: " + ("a group failed after its checks passed") + " at std.args:2098:13"))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.args:2093:5"))
        }
    }
}

