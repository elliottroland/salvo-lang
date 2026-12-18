package salvo.std.core.actor

fun eq(a: Int, b: Int): Boolean {
    return salvo.std.runtime.routing.sameActor((a), (b))
}

data class Mailbox(
    val capacity: Int,
)

object __Codec_Mailbox_ : salvo.WireCodec<Mailbox> {
    override fun enc(v: Mailbox, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.capacity, out)
    }
    override fun dec(inp: salvo.WireIn): Mailbox = Mailbox(salvo.IntCodec.dec(inp))
}

fun pool(size: Int): Int {
    val p: Int = salvo.std.runtime.newPoolOf(size, (-1))
    salvo.std.runtime.routing.adopt(p)
    return (p)
}

data class Fault(
    val reason: String,
)

object __Codec_Fault_ : salvo.WireCodec<Fault> {
    override fun enc(v: Fault, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): Fault = Fault(salvo.StrCodec.dec(inp))
}

interface Faults {
    fun faulted(fault: Fault)
    interface Message
    data class Faulted(
        val fault: Fault,
    ) : Message
}

object __Codec_Faults_Faulted_ : salvo.WireCodec<Faults.Faulted> {
    override fun enc(v: Faults.Faulted, out: salvo.WireOut) {
        __Codec_Fault_.enc(v.fault, out)
    }
    override fun dec(inp: salvo.WireIn): Faults.Faulted = Faults.Faulted(__Codec_Fault_.dec(inp))
}

class __Mon_Faults_(
    private val inner: Faults,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Faults {
    override fun faulted(fault: Fault) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.faulted(fault) } finally { lock.unlock() }
    }
}

data class Exit(
    val reason: String,
)

object __Codec_Exit_ : salvo.WireCodec<Exit> {
    override fun enc(v: Exit, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): Exit = Exit(salvo.StrCodec.dec(inp))
}

fun watch(target: Int, onExit: salvo.SalvoReply) {
    val __subject__1_: salvo.std.runtime.Token? = (onExit).takeLocal()
    if ((__subject__1_ != null)) {
        val t: salvo.std.runtime.Token = __subject__1_!!
        salvo.std.runtime.watch((target), t)
    }
}

data class Idle(
    val parkedGates: Int,
    val parkedTokens: Int,
)

object __Codec_Idle_ : salvo.WireCodec<Idle> {
    override fun enc(v: Idle, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.parkedGates, out)
        salvo.IntCodec.enc(v.parkedTokens, out)
    }
    override fun dec(inp: salvo.WireIn): Idle = Idle(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun onIdle(p: Int, notify: salvo.SalvoReply) {
    val __subject__1_: salvo.std.runtime.Token? = (notify).takeLocal()
    if ((__subject__1_ != null)) {
        val t: salvo.std.runtime.Token = __subject__1_!!
        salvo.std.runtime.onIdle((p), t)
    }
}


sealed class __Msg_Faults_ {
    class Faulted(val fault: Fault) : __Msg_Faults_()
}

object __Codec___Msg_Faults__ : salvo.WireCodec<__Msg_Faults_> {
    override fun enc(v: __Msg_Faults_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Faults_.Faulted -> { salvo.StrCodec.enc("faulted", out); __Codec_Fault_.enc(v.fault, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Faults_ = when (salvo.StrCodec.dec(inp)) {
            "faulted" -> __Msg_Faults_.Faulted(__Codec_Fault_.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Faults_: String = "b2ab28f759af3855"

class __Stub_Faults_(private val addr_: Int) : Faults {
    override fun faulted(fault: Fault) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Faults_.Faulted(fault), __PROTO_Faults_, __Codec___Msg_Faults__)
    }
}

