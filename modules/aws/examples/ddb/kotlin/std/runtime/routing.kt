package salvo.std.runtime.routing

val __module_use0_: Routes by kotlin.lazy {
    val __module_use0_: Routes = Routes()
    __module_use0_
}

val __module_use0_0_: RouteTable by kotlin.lazy {
    val __lock___module_use0__ = java.util.concurrent.locks.ReentrantLock()
    val __module_use0_0_: RouteTable = __Mon_RouteTable_(__module_use0_, __lock___module_use0__)
    __module_use0_0_
}

fun decodeMessagePlatform_(addr: Int, proto: String, payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.Dyn? = salvo.platform.std.runtime.routing.decodeMessage(addr, proto, payload)

fun decodeWaiterAnswerPlatform_(wid: Int, payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.Dyn? = salvo.platform.std.runtime.routing.decodeWaiterAnswer(wid, payload)

fun decodeTaskAnswerPlatform_(key: Long, payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.Dyn? = salvo.platform.std.runtime.routing.decodeTaskAnswer(key, payload)

fun rawAnswerPlatform_(payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.Dyn = salvo.platform.std.runtime.routing.rawAnswer(payload)

fun controlMessagePlatform_(sink: Int, from: Long, payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.Dyn? = salvo.platform.std.runtime.routing.controlMessage(sink, from, payload)

fun wireOutPlatform_(from: Long, to: salvo.platform.std.core.bytes.Bytes, frame: salvo.platform.std.core.bytes.Bytes) = salvo.platform.std.runtime.routing.wireOut(from, to, frame)

data class MsgFrame(
    val to: Long,
    val actor: Long,
    val bits: Long,
    val from: Long,
    val proto: String,
    val payload: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_MsgFrame_ : salvo.WireCodec<MsgFrame> {
    override fun enc(v: MsgFrame, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.to, out)
        salvo.LongCodec.enc(v.actor, out)
        salvo.LongCodec.enc(v.bits, out)
        salvo.LongCodec.enc(v.from, out)
        salvo.StrCodec.enc(v.proto, out)
        salvo.BytesCodec.enc(v.payload, out)
    }
    override fun dec(inp: salvo.WireIn): MsgFrame = MsgFrame(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

data class AnswerFrame(
    val to: Long,
    val kind: Int,
    val id: Long,
    val slot: Long,
    val bits: Long,
    val payload: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_AnswerFrame_ : salvo.WireCodec<AnswerFrame> {
    override fun enc(v: AnswerFrame, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.to, out)
        salvo.IntCodec.enc(v.kind, out)
        salvo.LongCodec.enc(v.id, out)
        salvo.LongCodec.enc(v.slot, out)
        salvo.LongCodec.enc(v.bits, out)
        salvo.BytesCodec.enc(v.payload, out)
    }
    override fun dec(inp: salvo.WireIn): AnswerFrame = AnswerFrame(salvo.LongCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

data class GrantFrame(
    val to: Long,
    val host: Long,
    val actor: Long,
    val bits: Long,
    val n: Int,
)

object __Codec_GrantFrame_ : salvo.WireCodec<GrantFrame> {
    override fun enc(v: GrantFrame, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.to, out)
        salvo.LongCodec.enc(v.host, out)
        salvo.LongCodec.enc(v.actor, out)
        salvo.LongCodec.enc(v.bits, out)
        salvo.IntCodec.enc(v.n, out)
    }
    override fun dec(inp: salvo.WireIn): GrantFrame = GrantFrame(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.IntCodec.dec(inp))
}

data class OpenFrame(
    val to: Long,
    val actor: Long,
    val bits: Long,
    val from: Long,
)

object __Codec_OpenFrame_ : salvo.WireCodec<OpenFrame> {
    override fun enc(v: OpenFrame, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.to, out)
        salvo.LongCodec.enc(v.actor, out)
        salvo.LongCodec.enc(v.bits, out)
        salvo.LongCodec.enc(v.from, out)
    }
    override fun dec(inp: salvo.WireIn): OpenFrame = OpenFrame(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp))
}

data class ControlFrame(
    val to: Long,
    val from: Long,
    val channel: String,
    val payload: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_ControlFrame_ : salvo.WireCodec<ControlFrame> {
    override fun enc(v: ControlFrame, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.to, out)
        salvo.LongCodec.enc(v.from, out)
        salvo.StrCodec.enc(v.channel, out)
        salvo.BytesCodec.enc(v.payload, out)
    }
    override fun dec(inp: salvo.WireIn): ControlFrame = ControlFrame(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

data class RemoteRef(
    val node: Long,
    val actor: Long,
    val bits: Long,
)

object __Codec_RemoteRef_ : salvo.WireCodec<RemoteRef> {
    override fun enc(v: RemoteRef, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.node, out)
        salvo.LongCodec.enc(v.actor, out)
        salvo.LongCodec.enc(v.bits, out)
    }
    override fun dec(inp: salvo.WireIn): RemoteRef = RemoteRef(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp))
}

data class ReplyParts(
    val node: Long,
    val kind: Int,
    val id: Long,
    val slot: Long,
    val bits: Long,
)

object __Codec_ReplyParts_ : salvo.WireCodec<ReplyParts> {
    override fun enc(v: ReplyParts, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.node, out)
        salvo.IntCodec.enc(v.kind, out)
        salvo.LongCodec.enc(v.id, out)
        salvo.LongCodec.enc(v.slot, out)
        salvo.LongCodec.enc(v.bits, out)
    }
    override fun dec(inp: salvo.WireIn): ReplyParts = ReplyParts(salvo.LongCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp))
}

data class ControlKey(
    val node: Long,
    val channel: String,
)

object __Codec_ControlKey_ : salvo.WireCodec<ControlKey> {
    override fun enc(v: ControlKey, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.node, out)
        salvo.StrCodec.enc(v.channel, out)
    }
    override fun dec(inp: salvo.WireIn): ControlKey = ControlKey(salvo.LongCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Parked(
    val from: Long,
    val to: Long,
    val frame: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_Parked_ : salvo.WireCodec<Parked> {
    override fun enc(v: Parked, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.from, out)
        salvo.LongCodec.enc(v.to, out)
        salvo.BytesCodec.enc(v.frame, out)
    }
    override fun dec(inp: salvo.WireIn): Parked = Parked(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

data class Staged(
    val from: Long,
    val to: salvo.platform.std.core.bytes.Bytes,
    val frame: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_Staged_ : salvo.WireCodec<Staged> {
    override fun enc(v: Staged, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.from, out)
        salvo.BytesCodec.enc(v.to, out)
        salvo.BytesCodec.enc(v.frame, out)
    }
    override fun dec(inp: salvo.WireIn): Staged = Staged(salvo.LongCodec.dec(inp), salvo.BytesCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

data class ExportedTask(
    val pool: Int,
    val body: salvo.platform.std.runtime.Body,
)

fun dropExportedTask(t: ExportedTask) {
    val __destructured__1_: ExportedTask = t
    val pool: Int = __destructured__1_.pool
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    salvo.std.runtime.dropBodyPlatform_(body)
}

data class Found(
    val idx: Int,
)

object __Codec_Found_ : salvo.WireCodec<Found> {
    override fun enc(v: Found, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.idx, out)
    }
    override fun dec(inp: salvo.WireIn): Found = Found(salvo.IntCodec.dec(inp))
}

class MakeProxy

object __Codec_MakeProxy_ : salvo.WireCodec<MakeProxy> {
    override fun enc(v: MakeProxy, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): MakeProxy = MakeProxy()
}

class MakeDead

object __Codec_MakeDead_ : salvo.WireCodec<MakeDead> {
    override fun enc(v: MakeDead, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): MakeDead = MakeDead()
}

interface RouteTable {
    fun nodeOfPool(pool: Int): Long
    fun adoptPool(pool: Int, node: Long)
    fun addNode(): Long
    fun hosts(node: Long): Boolean
    fun identityOf(addr: Int, pool: Int): RemoteRef
    fun findImport(r: RemoteRef, here: Long): salvo.Union3<Found, MakeProxy, MakeDead>
    fun registerProxy(r: RemoteRef, idx: Int, here: Long): Int
    fun registerDead(idx: Int): Int
    fun isProxy(addr: Int): Boolean
    fun proxyRef(addr: Int): RemoteRef?
    fun takeCredit(addr: Int, me: salvo.platform.std.runtime.Parker): Int
    fun stage(from: Long, to: Long, frame: salvo.platform.std.core.bytes.Bytes)
    fun grant(addr: Int, pool: Int, from: Long, n: Int)
    fun takeOutbox(): salvo.platform.std.core.list.MutList<Staged>
    fun addRoute(node: Long, at: salvo.platform.std.core.bytes.Bytes)
    fun setOutbound(node: Long)
    fun hasOutbound(node: Long): Boolean
    fun accepts(to: Long, actor: Long, claimed: Long): Boolean
    fun received(idx: Int)
    fun credited(r: RemoteRef, to: Long, n: Int): Boolean
    fun held(idx: Int): Int
    fun putTask(key: Long, t: ExportedTask)
    fun takeTask(key: Long): ExportedTask?
    fun watchChannel(node: Long, channel: String, sink: Int)
    fun channelSink(node: Long, channel: String): Int
    fun setProtocols(table: List<kotlin.Pair<String, String>>)
    fun protocols(): List<kotlin.Pair<String, String>>
    fun setPeer(node: Long, table: List<kotlin.Pair<String, String>>)
    fun peerHash(node: Long, protocol: String): String?
    fun forgetNode(node: Long): List<Int>
    fun creditsOf(addr: Int): Int?
    fun setView(group: Int, members: List<Int>)
    fun viewOf(group: Int): List<Int>
    fun versionOf(group: Int): Long
    fun bump(group: Int)
    fun addViewWaiter(group: Int, seen: Long, me: salvo.platform.std.runtime.Parker): Long
    fun dropViewWaiter(id: Long)
}

class __Mon_RouteTable_(
    private val inner: RouteTable,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : RouteTable {
    override fun nodeOfPool(pool: Int): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.nodeOfPool(pool) } finally { lock.unlock() }
    }
    override fun adoptPool(pool: Int, node: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.adoptPool(pool, node) } finally { lock.unlock() }
    }
    override fun addNode(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.addNode() } finally { lock.unlock() }
    }
    override fun hosts(node: Long): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.hosts(node) } finally { lock.unlock() }
    }
    override fun identityOf(addr: Int, pool: Int): RemoteRef {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.identityOf(addr, pool) } finally { lock.unlock() }
    }
    override fun findImport(r: RemoteRef, here: Long): salvo.Union3<Found, MakeProxy, MakeDead> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.findImport(r, here) } finally { lock.unlock() }
    }
    override fun registerProxy(r: RemoteRef, idx: Int, here: Long): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.registerProxy(r, idx, here) } finally { lock.unlock() }
    }
    override fun registerDead(idx: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.registerDead(idx) } finally { lock.unlock() }
    }
    override fun isProxy(addr: Int): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.isProxy(addr) } finally { lock.unlock() }
    }
    override fun proxyRef(addr: Int): RemoteRef? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.proxyRef(addr) } finally { lock.unlock() }
    }
    override fun takeCredit(addr: Int, me: salvo.platform.std.runtime.Parker): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeCredit(addr, me) } finally { lock.unlock() }
    }
    override fun stage(from: Long, to: Long, frame: salvo.platform.std.core.bytes.Bytes) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.stage(from, to, frame) } finally { lock.unlock() }
    }
    override fun grant(addr: Int, pool: Int, from: Long, n: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.grant(addr, pool, from, n) } finally { lock.unlock() }
    }
    override fun takeOutbox(): salvo.platform.std.core.list.MutList<Staged> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeOutbox() } finally { lock.unlock() }
    }
    override fun addRoute(node: Long, at: salvo.platform.std.core.bytes.Bytes) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.addRoute(node, at) } finally { lock.unlock() }
    }
    override fun setOutbound(node: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.setOutbound(node) } finally { lock.unlock() }
    }
    override fun hasOutbound(node: Long): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.hasOutbound(node) } finally { lock.unlock() }
    }
    override fun accepts(to: Long, actor: Long, claimed: Long): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.accepts(to, actor, claimed) } finally { lock.unlock() }
    }
    override fun received(idx: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.received(idx) } finally { lock.unlock() }
    }
    override fun credited(r: RemoteRef, to: Long, n: Int): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.credited(r, to, n) } finally { lock.unlock() }
    }
    override fun held(idx: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.held(idx) } finally { lock.unlock() }
    }
    override fun putTask(key: Long, t: ExportedTask) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.putTask(key, t) } finally { lock.unlock() }
    }
    override fun takeTask(key: Long): ExportedTask? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeTask(key) } finally { lock.unlock() }
    }
    override fun watchChannel(node: Long, channel: String, sink: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.watchChannel(node, channel, sink) } finally { lock.unlock() }
    }
    override fun channelSink(node: Long, channel: String): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.channelSink(node, channel) } finally { lock.unlock() }
    }
    override fun setProtocols(table: List<kotlin.Pair<String, String>>) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.setProtocols(table) } finally { lock.unlock() }
    }
    override fun protocols(): List<kotlin.Pair<String, String>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.protocols() } finally { lock.unlock() }
    }
    override fun setPeer(node: Long, table: List<kotlin.Pair<String, String>>) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.setPeer(node, table) } finally { lock.unlock() }
    }
    override fun peerHash(node: Long, protocol: String): String? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.peerHash(node, protocol) } finally { lock.unlock() }
    }
    override fun forgetNode(node: Long): List<Int> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.forgetNode(node) } finally { lock.unlock() }
    }
    override fun creditsOf(addr: Int): Int? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.creditsOf(addr) } finally { lock.unlock() }
    }
    override fun setView(group: Int, members: List<Int>) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.setView(group, members) } finally { lock.unlock() }
    }
    override fun viewOf(group: Int): List<Int> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.viewOf(group) } finally { lock.unlock() }
    }
    override fun versionOf(group: Int): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.versionOf(group) } finally { lock.unlock() }
    }
    override fun bump(group: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.bump(group) } finally { lock.unlock() }
    }
    override fun addViewWaiter(group: Int, seen: Long, me: salvo.platform.std.runtime.Parker): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.addViewWaiter(group, seen, me) } finally { lock.unlock() }
    }
    override fun dropViewWaiter(id: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.dropViewWaiter(id) } finally { lock.unlock() }
    }
}

fun versionIn(versions: salvo.platform.std.core.map.Map<Int, Long>, group: Int): Long {
    val v: Long? = salvo.std.core.map.getPlatform_(versions, group, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((v != null)) {
        val n: Long = v!!
        return n
    }
    return 0L
}

fun bumpIn(versions: salvo.platform.std.core.map.MutMap<Int, Long>, waiters: salvo.platform.std.core.list.MutList<ViewWaiter>, group: Int) {
    salvo.std.core.map.putPlatform_(versions, group, (salvo.std.runtime.routing.versionIn(versions, group) + 1L), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(waiters)))) {
            break
        }
        if ((kotlin.run {
            val __proj__2_: ViewWaiter = kotlin.run {
                val __pick1_: ViewWaiter? = salvo.std.core.list.getPlatform_(waiters, i)
                when {
                    (__pick1_ != null) -> {
                        val __pick1__1_: ViewWaiter = __pick1_!!
                        __pick1__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:371:32")
                    }
                }
            }
            __proj__2_.group
        } == group)) {
            val w: ViewWaiter = kotlin.run {
                val __pick2_: ViewWaiter? = salvo.std.core.list.removeAtPlatform_(waiters, i)
                when {
                    (__pick2_ != null) -> {
                        val __pick2__3_: ViewWaiter = __pick2_!!
                        __pick2__3_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:372:52")
                    }
                }
            }
            salvo.std.runtime.unparkPlatform_(w.parker)
        } else {
            i = (i + 1)
        }
    }
}

data class ViewWaiter(
    val group: Int,
    val id: Long,
    val parker: salvo.platform.std.runtime.Parker,
)

class Routes : RouteTable {
    var nodeId: Long = 0L
    var hosted: salvo.platform.std.core.set.MutSet<Long> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<Long>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var poolNode: salvo.platform.std.core.map.MutMap<Int, Long> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, Long>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var bits: salvo.platform.std.core.map.MutMap<Int, Long> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, Long>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var remote: salvo.platform.std.core.map.MutMap<Int, RemoteRef> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, RemoteRef>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var proxies: salvo.platform.std.core.map.MutMap<RemoteRef, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<RemoteRef, Int>>(), { __a0_ -> salvo.std.runtime.routing.hash__RemoteRef_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(__a0_, __a1_) })
    var credits: salvo.platform.std.core.map.MutMap<Int, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, Int>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var heldN: salvo.platform.std.core.map.MutMap<Int, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, Int>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var routes: salvo.platform.std.core.map.MutMap<Long, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Long, salvo.platform.std.core.bytes.Bytes>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var outbound: salvo.platform.std.core.set.MutSet<Long> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<Long>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var parked: salvo.platform.std.core.list.MutList<Parked> = mutableListOf<Parked>()
    var outbox: salvo.platform.std.core.list.MutList<Staged> = mutableListOf<Staged>()
    var taskKeys: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var tasks: salvo.platform.std.core.list.MutList<ExportedTask> = mutableListOf<ExportedTask>()
    var controls: salvo.platform.std.core.map.MutMap<ControlKey, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<ControlKey, Int>>(), { __a0_ -> salvo.std.runtime.routing.hash__ControlKey_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__ControlKey_ControlKey_(__a0_, __a1_) })
    var local: List<kotlin.Pair<String, String>> = salvo.std.core.list.List()
    var peers: salvo.platform.std.core.map.MutMap<Long, List<kotlin.Pair<String, String>>> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Long, List<kotlin.Pair<String, String>>>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var deadEntry: Int = (-1)
    var creditWaiters: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker> = mutableListOf<salvo.platform.std.runtime.Parker>()
    var views: salvo.platform.std.core.map.MutMap<Int, List<Int>> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, List<Int>>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var versions: salvo.platform.std.core.map.MutMap<Int, Long> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Int, Long>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var viewWaiters: salvo.platform.std.core.list.MutList<ViewWaiter> = mutableListOf<ViewWaiter>()
    var nextWaiter: Long = 0L
    init {
        nodeId = salvo.std.runtime.routing.freshNode()
        salvo.std.core.set.addPlatform_(hosted, nodeId, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.putPlatform_(poolNode, 0, nodeId, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun nodeOfPool(pool: Int): Long {
        return salvo.std.runtime.routing.nodeIn(poolNode, nodeId, pool)
    }
    override fun adoptPool(pool: Int, node: Long) {
        salvo.std.core.map.putPlatform_(poolNode, pool, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun addNode(): Long {
        val n: Long = salvo.std.runtime.routing.freshNode()
        salvo.std.core.set.addPlatform_(hosted, n, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return n
    }
    override fun hosts(node: Long): Boolean {
        return salvo.std.core.set.containsPlatform_(hosted, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun identityOf(addr: Int, pool: Int): RemoteRef {
        return salvo.std.runtime.routing.identityIn(remote, bits, poolNode, nodeId, addr, pool)
    }
    override fun findImport(r: RemoteRef, here: Long): salvo.Union3<Found, MakeProxy, MakeDead> {
        if ((r.node == here)) {
            val idx: Int = (r.actor).toInt()
            val b: Long? = salvo.std.core.map.getPlatform_(bits, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            if ((if ((!(salvo.std.core.map.containsKeyPlatform_(remote, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) && (b != null))) {
                val known: Long = b!!
                (known == r.bits)
            } else {
                false
            })) {
                val known: Long = b!!
                return salvo.Union3.U1<Found, MakeProxy, MakeDead>(Found(idx = idx))
            }
            if ((deadEntry >= 0)) {
                return salvo.Union3.U1<Found, MakeProxy, MakeDead>(Found(idx = deadEntry))
            }
            return salvo.Union3.U3<Found, MakeProxy, MakeDead>(MakeDead())
        }
        val p: Int? = salvo.std.core.map.getPlatform_(proxies, r, { __a0_ -> salvo.std.runtime.routing.hash__RemoteRef_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(__a0_, __a1_) })
        if ((p != null)) {
            val idx: Int = p!!
            return salvo.Union3.U1<Found, MakeProxy, MakeDead>(Found(idx = idx))
        }
        return salvo.Union3.U2<Found, MakeProxy, MakeDead>(MakeProxy())
    }
    override fun registerProxy(r: RemoteRef, idx: Int, here: Long): Int {
        val existing: Int? = salvo.std.core.map.getPlatform_(proxies, r, { __a0_ -> salvo.std.runtime.routing.hash__RemoteRef_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(__a0_, __a1_) })
        if ((existing != null)) {
            val e: Int = existing!!
            return e
        }
        salvo.std.core.map.putPlatform_(remote, idx, r, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.putPlatform_(proxies, r, idx, { __a0_ -> salvo.std.runtime.routing.hash__RemoteRef_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(__a0_, __a1_) })
        salvo.std.core.map.putPlatform_(credits, idx, 0, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val frame: salvo.platform.std.core.bytes.Bytes = salvo.salvoEncode(salvo.Union5.U4<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(OpenFrame(to = r.node, actor = r.actor, bits = r.bits, from = here)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
        salvo.std.runtime.routing.stageIn(routes, outbound, outbox, parked, here, r.node, frame)
        return idx
    }
    override fun registerDead(idx: Int): Int {
        if ((deadEntry >= 0)) {
            return deadEntry
        }
        deadEntry = idx
        return deadEntry
    }
    override fun isProxy(addr: Int): Boolean {
        return salvo.std.core.map.containsKeyPlatform_(remote, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun proxyRef(addr: Int): RemoteRef? {
        val r: RemoteRef? = salvo.std.core.map.getPlatform_(remote, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((r != null)) {
            val found: RemoteRef = r!!
            return found
        }
        return null
    }
    override fun takeCredit(addr: Int, me: salvo.platform.std.runtime.Parker): Int {
        val c: Int? = salvo.std.core.map.getPlatform_(credits, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((c != null)) {
            val n: Int = c!!
            if ((n > 0)) {
                salvo.std.core.map.putPlatform_(credits, addr, (n - 1), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                salvo.std.core.map.putPlatform_(heldN, addr, (salvo.std.runtime.routing.heldIn(heldN, addr) + 1), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                return 1
            }
            salvo.std.core.list.addPlatform_(creditWaiters, me)
            return 0
        }
        return (-1)
    }
    override fun stage(from: Long, to: Long, frame: salvo.platform.std.core.bytes.Bytes) {
        salvo.std.runtime.routing.stageIn(routes, outbound, outbox, parked, from, to, frame)
    }
    override fun grant(addr: Int, pool: Int, from: Long, n: Int) {
        salvo.std.core.map.putPlatform_(heldN, addr, (salvo.std.runtime.routing.heldIn(heldN, addr) + n), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val me: RemoteRef = salvo.std.runtime.routing.identityIn(remote, bits, poolNode, nodeId, addr, pool)
        val frame: salvo.platform.std.core.bytes.Bytes = salvo.salvoEncode(salvo.Union5.U3<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(GrantFrame(to = from, host = me.node, actor = me.actor, bits = me.bits, n = n)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
        salvo.std.runtime.routing.stageIn(routes, outbound, outbox, parked, me.node, from, frame)
    }
    override fun takeOutbox(): salvo.platform.std.core.list.MutList<Staged> {
        val out: salvo.platform.std.core.list.MutList<Staged> = mutableListOf<Staged>()
        while (true) {
            if (!((salvo.std.core.list.sizePlatform_(outbox) > 0))) {
                break
            }
            salvo.std.core.list.addPlatform_(out, kotlin.run {
                val __pick3_: Staged? = salvo.std.core.list.removeAtPlatform_(outbox, 0)
                when {
                    (__pick3_ != null) -> {
                        val __pick3__1_: Staged = __pick3_!!
                        __pick3__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:535:46")
                    }
                }
            })
        }
        return out
    }
    override fun addRoute(node: Long, at: salvo.platform.std.core.bytes.Bytes) {
        salvo.std.core.map.putPlatform_(routes, node, at, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.runtime.routing.restage(routes, outbound, outbox, parked)
    }
    override fun setOutbound(node: Long) {
        salvo.std.core.set.addPlatform_(outbound, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.runtime.routing.restage(routes, outbound, outbox, parked)
    }
    override fun hasOutbound(node: Long): Boolean {
        return salvo.std.core.set.containsPlatform_(outbound, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun accepts(to: Long, actor: Long, claimed: Long): Boolean {
        if (!(salvo.std.core.set.containsPlatform_(hosted, to, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            return false
        }
        val idx: Int = (actor).toInt()
        val b: Long? = salvo.std.core.map.getPlatform_(bits, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((if ((!(salvo.std.core.map.containsKeyPlatform_(remote, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) && (b != null))) {
            val known: Long = b!!
            (known == claimed)
        } else {
            false
        })) {
            val known: Long = b!!
            return true
        }
        return false
    }
    override fun received(idx: Int) {
        val h: Int = salvo.std.runtime.routing.heldIn(heldN, idx)
        if ((h > 0)) {
            salvo.std.core.map.putPlatform_(heldN, idx, (h - 1), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        }
    }
    override fun credited(r: RemoteRef, to: Long, n: Int): Boolean {
        if (!(salvo.std.core.set.containsPlatform_(hosted, to, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            return false
        }
        val p: Int? = salvo.std.core.map.getPlatform_(proxies, r, { __a0_ -> salvo.std.runtime.routing.hash__RemoteRef_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(__a0_, __a1_) })
        if ((p != null)) {
            val idx: Int = p!!
            val i: Int = idx
            val c: Int? = salvo.std.core.map.getPlatform_(credits, i, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            var now: Int = 0
            if ((c != null)) {
                val have: Int = c!!
                now = have
            }
            salvo.std.core.map.putPlatform_(credits, i, (now + n), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            var h: Int = (salvo.std.runtime.routing.heldIn(heldN, i) - n)
            if ((h < 0)) {
                h = 0
            }
            salvo.std.core.map.putPlatform_(heldN, i, h, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            salvo.std.runtime.routing.wakeSenders(creditWaiters)
            return true
        }
        return false
    }
    override fun held(idx: Int): Int {
        return salvo.std.runtime.routing.heldIn(heldN, idx)
    }
    override fun putTask(key: Long, t: ExportedTask) {
        salvo.std.core.list.addPlatform_(taskKeys, key)
        salvo.std.core.list.addPlatform_(tasks, t)
    }
    override fun takeTask(key: Long): ExportedTask? {
        var i: Int = 0
        while (true) {
            if (!((i < salvo.std.core.list.sizePlatform_(taskKeys)))) {
                break
            }
            if ((kotlin.run {
                val __pick4_: Long? = salvo.std.core.list.getPlatform_(taskKeys, i)
                when {
                    (__pick4_ != null) -> {
                        val __pick4__1_: Long = __pick4_!!
                        __pick4__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:609:38")
                    }
                }
            } == key)) {
                val _k: Long? = salvo.std.core.list.removeAtPlatform_(taskKeys, i)
                return salvo.std.core.list.removeAtPlatform_(tasks, i)
            }
            i = (i + 1)
        }
        return null
    }
    override fun watchChannel(node: Long, channel: String, sink: Int) {
        salvo.std.core.map.putPlatform_(controls, ControlKey(node = node, channel = channel), sink, { __a0_ -> salvo.std.runtime.routing.hash__ControlKey_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__ControlKey_ControlKey_(__a0_, __a1_) })
    }
    override fun channelSink(node: Long, channel: String): Int {
        val s: Int? = salvo.std.core.map.getPlatform_(controls, ControlKey(node = node, channel = channel), { __a0_ -> salvo.std.runtime.routing.hash__ControlKey_(__a0_) }, { __a0_, __a1_ -> salvo.std.runtime.routing.eq__ControlKey_ControlKey_(__a0_, __a1_) })
        if ((s != null)) {
            val sink: Int = s!!
            return sink
        }
        return (-1)
    }
    override fun setProtocols(table: List<kotlin.Pair<String, String>>) {
        local = table
    }
    override fun protocols(): List<kotlin.Pair<String, String>> {
        return local
    }
    override fun setPeer(node: Long, table: List<kotlin.Pair<String, String>>) {
        salvo.std.core.map.putPlatform_(peers, node, table, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun peerHash(node: Long, protocol: String): String? {
        val t: List<kotlin.Pair<String, String>>? = salvo.std.core.map.getPlatform_(peers, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((t != null)) {
            val table: List<kotlin.Pair<String, String>> = t!!
            for (entry in salvo.platform.std.core.list.each(table)) {
                val __destructured__1_: kotlin.Pair<String, String> = entry
                val name: String = __destructured__1_.first
                val hash: String = __destructured__1_.second
                if (((name) == (protocol))) {
                    return hash
                }
            }
        }
        return null
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun forgetNode(node: Long): List<Int> {
        val _route: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.removePlatform_(routes, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val _peer: List<kotlin.Pair<String, String>>? = salvo.std.core.map.removePlatform_(peers, node, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val gone: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
        val __pass__1_: salvo.std.core.map.MapKeyIter<Int> = salvo.std.core.map.keys(remote)
        while (true) {
            val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
            when {
                (__step__2_ is salvo.Union2.U1<*, *>) -> {
                    val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                    val idx: Int = __emitted__3_
                    val r: RemoteRef? = salvo.std.core.map.getPlatform_(remote, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                    if ((r != null)) {
                        val found: RemoteRef = r!!
                        if ((found.node == node)) {
                            salvo.std.core.list.addPlatform_(gone, idx)
                        }
                    }
                }
                else -> {
                    break
                }
            }
        }
        salvo.std.runtime.routing.wakeSenders(creditWaiters)
        return gone
    }
    override fun setView(group: Int, members: List<Int>) {
        salvo.std.core.map.putPlatform_(views, group, members, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.runtime.routing.bumpIn(versions, viewWaiters, group)
    }
    override fun viewOf(group: Int): List<Int> {
        val v: List<Int>? = salvo.std.core.map.getPlatform_(views, group, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((v != null)) {
            val found: List<Int> = v!!
            return found
        }
        return salvo.std.core.list.List()
    }
    override fun versionOf(group: Int): Long {
        return salvo.std.runtime.routing.versionIn(versions, group)
    }
    override fun bump(group: Int) {
        salvo.std.runtime.routing.bumpIn(versions, viewWaiters, group)
    }
    override fun addViewWaiter(group: Int, seen: Long, me: salvo.platform.std.runtime.Parker): Long {
        if ((salvo.std.runtime.routing.versionIn(versions, group) != seen)) {
            return (-1L)
        }
        nextWaiter = (nextWaiter + 1L)
        salvo.std.core.list.addPlatform_(viewWaiters, ViewWaiter(group = group, id = nextWaiter, parker = me))
        return nextWaiter
    }
    override fun dropViewWaiter(id: Long) {
        var i: Int = 0
        while (true) {
            if (!((i < salvo.std.core.list.sizePlatform_(viewWaiters)))) {
                break
            }
            if ((kotlin.run {
                val __proj__2_: ViewWaiter = kotlin.run {
                    val __pick5_: ViewWaiter? = salvo.std.core.list.getPlatform_(viewWaiters, i)
                    when {
                        (__pick5_ != null) -> {
                            val __pick5__1_: ViewWaiter = __pick5_!!
                            __pick5__1_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.runtime.routing:704:41")
                        }
                    }
                }
                __proj__2_.id
            } == id)) {
                val _w: ViewWaiter? = salvo.std.core.list.removeAtPlatform_(viewWaiters, i)
                return
            }
            i = (i + 1)
        }
    }
    override fun creditsOf(addr: Int): Int? {
        val c: Int? = salvo.std.core.map.getPlatform_(credits, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((c != null)) {
            val n: Int = c!!
            return n
        }
        return null
    }
}

fun nodeIn(poolNode: salvo.platform.std.core.map.Map<Int, Long>, nodeId: Long, pool: Int): Long {
    val n: Long? = salvo.std.core.map.getPlatform_(poolNode, pool, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((n != null)) {
        val v: Long = n!!
        return v
    }
    return nodeId
}

fun heldIn(heldN: salvo.platform.std.core.map.Map<Int, Int>, idx: Int): Int {
    val h: Int? = salvo.std.core.map.getPlatform_(heldN, idx, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((h != null)) {
        val n: Int = h!!
        return n
    }
    return 0
}

fun identityIn(remote: salvo.platform.std.core.map.Map<Int, RemoteRef>, bits: salvo.platform.std.core.map.MutMap<Int, Long>, poolNode: salvo.platform.std.core.map.Map<Int, Long>, nodeId: Long, addr: Int, pool: Int): RemoteRef {
    val r: RemoteRef? = salvo.std.core.map.getPlatform_(remote, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((r != null)) {
        val found: RemoteRef = r!!
        return found
    }
    val n: Long = salvo.std.runtime.routing.nodeIn(poolNode, nodeId, pool)
    val b: Long? = salvo.std.core.map.getPlatform_(bits, addr, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((b != null)) {
        val known: Long = b!!
        return RemoteRef(node = n, actor = (addr).toLong(), bits = known)
    }
    val minted: Long = salvo.std.runtime.identityBits()
    salvo.std.core.map.putPlatform_(bits, addr, minted, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    return RemoteRef(node = n, actor = (addr).toLong(), bits = minted)
}

fun wakeSenders(waiters: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>) {
    while (true) {
        if (!((salvo.std.core.list.sizePlatform_(waiters) > 0))) {
            break
        }
        salvo.std.runtime.unparkPlatform_(kotlin.run {
            val __pick6_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeAtPlatform_(waiters, 0)
            when {
                (__pick6_ != null) -> {
                    val __pick6__1_: salvo.platform.std.runtime.Parker = __pick6_!!
                    __pick6__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime.routing:769:41")
                }
            }
        })
    }
}

fun stageIn(routes: salvo.platform.std.core.map.Map<Long, salvo.platform.std.core.bytes.Bytes>, outbound: salvo.platform.std.core.set.Set<Long>, outbox: salvo.platform.std.core.list.MutList<Staged>, parked: salvo.platform.std.core.list.MutList<Parked>, from: Long, to: Long, frame: salvo.platform.std.core.bytes.Bytes) {
    val ep: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(routes, to, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((ep != null)) {
        val at: salvo.platform.std.core.bytes.Bytes = ep!!
        if (salvo.std.core.set.containsPlatform_(outbound, from, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            salvo.std.core.list.addPlatform_(outbox, Staged(from = from, to = at, frame = frame))
            return
        }
    }
    salvo.std.core.list.addPlatform_(parked, Parked(from = from, to = to, frame = frame))
}

fun restage(routes: salvo.platform.std.core.map.Map<Long, salvo.platform.std.core.bytes.Bytes>, outbound: salvo.platform.std.core.set.Set<Long>, outbox: salvo.platform.std.core.list.MutList<Staged>, parked: salvo.platform.std.core.list.MutList<Parked>) {
    val waiting: salvo.platform.std.core.list.MutList<Parked> = mutableListOf<Parked>()
    while (true) {
        if (!((salvo.std.core.list.sizePlatform_(parked) > 0))) {
            break
        }
        salvo.std.core.list.addPlatform_(waiting, kotlin.run {
            val __pick7_: Parked? = salvo.std.core.list.removeAtPlatform_(parked, 0)
            when {
                (__pick7_ != null) -> {
                    val __pick7__1_: Parked = __pick7_!!
                    __pick7__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime.routing:800:46")
                }
            }
        })
    }
    for (p in salvo.platform.std.core.list.each(waiting)) {
        salvo.std.runtime.routing.stageIn(routes, outbound, outbox, parked, p.from, p.to, p.frame)
    }
}

fun freshNode(): Long {
    val b: Long = salvo.std.runtime.identityBits()
    if ((b < 0L)) {
        return (-(b + 1L))
    }
    return b
}

fun hereNode(): Long {
    return __module_use0_0_.nodeOfPool(salvo.std.runtime.currentPool())
}

fun adopt(pool: Int) {
    __module_use0_0_.adoptPool(pool, salvo.std.runtime.routing.hereNode())
}

fun newNode(): Long {
    return __module_use0_0_.addNode()
}

fun poolAt(node: Long, n: Int): Int {
    val p: Int = salvo.std.runtime.newPoolOf(n, (-1))
    __module_use0_0_.adoptPool(p, node)
    return p
}

fun identity(addr: Int): RemoteRef {
    return __module_use0_0_.identityOf(addr, salvo.std.runtime.actorPool(addr))
}

fun sameActor(a: Int, b: Int): Boolean {
    if ((a == b)) {
        return true
    }
    if ((!(__module_use0_0_.isProxy(a)) && !(__module_use0_0_.isProxy(b)))) {
        return false
    }
    return salvo.std.runtime.routing.eq__RemoteRef_RemoteRef_(salvo.std.runtime.routing.identity(a), salvo.std.runtime.routing.identity(b))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun importAddr(node: Long, actor: Long, bits: Long): Int {
    val r: RemoteRef = RemoteRef(node = node, actor = actor, bits = bits)
    val here: Long = salvo.std.runtime.routing.hereNode()
    val found: salvo.Union3<Found, MakeProxy, MakeDead> = __module_use0_0_.findImport(r, here)
    if ((found is salvo.Union3.U1<*, *, *>)) {
        val f: Found = ((found as salvo.Union3.U1<*, *, *>).value as Found)
        return f.idx
    }
    val idx: Int = salvo.std.runtime.spawnInert()
    if ((found is salvo.Union3.U3<*, *, *>)) {
        val found__1_: MakeDead = ((found as salvo.Union3.U3<*, *, *>).value as MakeDead)
        salvo.std.runtime.killActor(idx, "unknown identity")
        return __module_use0_0_.registerDead(idx)
    }
    val got: Int = __module_use0_0_.registerProxy(r, idx, here)
    if ((got == idx)) {
        salvo.std.runtime.markProxy(idx)
    }
    salvo.std.runtime.routing.flush()
    return got
}

fun remote(addr: Int): Boolean {
    return __module_use0_0_.isProxy(addr)
}

fun sendRemote(addr: Int, proto: String, payload: salvo.platform.std.core.bytes.Bytes) {
    val r: RemoteRef? = __module_use0_0_.proxyRef(addr)
    if ((r == null)) {
        return
    }
    while (true) {
        val got: Int = __module_use0_0_.takeCredit(addr, salvo.std.runtime.thisParkerPlatform_())
        if ((got == 1)) {
            val from: Long = salvo.std.runtime.routing.hereNode()
            val r__1_: RemoteRef = r!!
            val frame: salvo.platform.std.core.bytes.Bytes = salvo.salvoEncode(salvo.Union5.U1<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(MsgFrame(to = r__1_.node, actor = r__1_.actor, bits = r__1_.bits, from = from, proto = proto, payload = payload)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
            __module_use0_0_.stage(from, r__1_.node, frame)
            salvo.std.runtime.routing.flush()
            return
        }
        if (((got < 0) || salvo.std.runtime.mailboxDead(addr))) {
            return
        }
        salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
        if (salvo.std.runtime.mailboxDead(addr)) {
            return
        }
    }
    throw AssertionError("salvo: unreachable at std.runtime.routing:921:5")
}

fun answerRemote(t: ReplyParts, payload: salvo.platform.std.core.bytes.Bytes) {
    val from: Long = salvo.std.runtime.routing.hereNode()
    val frame: salvo.platform.std.core.bytes.Bytes = salvo.salvoEncode(salvo.Union5.U2<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(AnswerFrame(to = t.node, kind = t.kind, id = t.id, slot = t.slot, bits = t.bits, payload = payload)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
    __module_use0_0_.stage(from, t.node, frame)
    salvo.std.runtime.routing.flush()
}

fun exportReply(e: salvo.std.runtime.Exported): ReplyParts {
    val __destructured__1_: salvo.std.runtime.Exported = e
    val kind: Int = __destructured__1_.kind
    val id: Int = __destructured__1_.id
    val slot: Long = __destructured__1_.slot
    val body: salvo.platform.std.runtime.Body? = __destructured__1_.body
    if ((kind == 2)) {
        if ((body != null)) {
            val b: salvo.platform.std.runtime.Body = body!!
            __module_use0_0_.putTask(slot, ExportedTask(pool = id, body = b))
        }
        return ReplyParts(node = __module_use0_0_.nodeOfPool(id), kind = 2, id = slot, slot = slot, bits = 0L)
    }
    if ((body != null)) {
        val b: salvo.platform.std.runtime.Body = body!!
        salvo.std.runtime.dropBodyPlatform_(b)
    }
    if ((kind == 1)) {
        return ReplyParts(node = __module_use0_0_.nodeOfPool(salvo.std.runtime.waiterPool(id)), kind = 1, id = (id).toLong(), slot = slot, bits = 0L)
    }
    val me: RemoteRef = salvo.std.runtime.routing.identity(id)
    return ReplyParts(node = me.node, kind = 0, id = me.actor, slot = slot, bits = me.bits)
}

fun creditBack(addr: Int, pool: Int, from: Long) {
    __module_use0_0_.grant(addr, pool, from, 1)
}

fun flush() {
    val out: salvo.platform.std.core.list.MutList<Staged> = __module_use0_0_.takeOutbox()
    for (s in salvo.platform.std.core.list.each(out)) {
        salvo.std.runtime.routing.wireOutPlatform_(s.from, s.to, s.frame)
    }
}

fun route(node: Long, at: salvo.platform.std.core.bytes.Bytes) {
    __module_use0_0_.addRoute(node, at)
    salvo.std.runtime.routing.flush()
}

fun outboundBound() {
    __module_use0_0_.setOutbound(salvo.std.runtime.routing.hereNode())
    salvo.std.runtime.routing.flush()
}

fun connected(): Boolean {
    return __module_use0_0_.hasOutbound(salvo.std.runtime.routing.hereNode())
}

fun credits(addr: Int): Int? {
    return __module_use0_0_.creditsOf(addr)
}

fun pending(addr: Int): Int {
    if (__module_use0_0_.isProxy(addr)) {
        return __module_use0_0_.held(addr)
    }
    return salvo.std.runtime.mailboxQueued(addr)
}

fun watchControl(channel: String, sink: Int) {
    __module_use0_0_.watchChannel(salvo.std.runtime.routing.hereNode(), channel, sink)
}

fun sendControl(to: Long, channel: String, payload: salvo.platform.std.core.bytes.Bytes) {
    val from: Long = salvo.std.runtime.routing.hereNode()
    val frame: salvo.platform.std.core.bytes.Bytes = salvo.salvoEncode(salvo.Union5.U5<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(ControlFrame(to = to, from = from, channel = channel, payload = payload)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
    __module_use0_0_.stage(from, to, frame)
    salvo.std.runtime.routing.flush()
}

fun controlFrame(channel: String, payload: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.core.bytes.Bytes {
    return salvo.salvoEncode(salvo.Union5.U5<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>(ControlFrame(to = 0L, from = salvo.std.runtime.routing.hereNode(), channel = channel, payload = payload)), salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
}

fun nodeLeft(node: Long) {
    for (idx in salvo.platform.std.core.list.each(__module_use0_0_.forgetNode(node))) {
        salvo.std.runtime.killActor(idx, "node left")
    }
}

fun registerProtocols(table: List<kotlin.Pair<String, String>>) {
    __module_use0_0_.setProtocols(table)
}

fun localProtocols(): List<kotlin.Pair<String, String>> {
    return __module_use0_0_.protocols()
}

fun setPeerProtocols(node: Long, table: List<kotlin.Pair<String, String>>) {
    __module_use0_0_.setPeer(node, table)
}

fun peerProtocol(node: Long, protocol: String): String? {
    return __module_use0_0_.peerHash(node, protocol)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun deliver(data: salvo.platform.std.core.bytes.Bytes): Boolean {
    val f: salvo.Union5<MsgFrame, AnswerFrame, GrantFrame, OpenFrame, ControlFrame>? = salvo.salvoDecode(data, salvo.Union5Codec(__Codec_MsgFrame_, __Codec_AnswerFrame_, __Codec_GrantFrame_, __Codec_OpenFrame_, __Codec_ControlFrame_))
    if ((f is salvo.Union5.U1<*, *, *, *, *>)) {
        val m: MsgFrame = ((f as salvo.Union5.U1<*, *, *, *, *>).value as MsgFrame)
        if (!(__module_use0_0_.accepts(m.to, m.actor, m.bits))) {
            return false
        }
        val idx: Int = (m.actor).toInt()
        val msg: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.routing.decodeMessagePlatform_(idx, m.proto, m.payload)
        if ((msg != null)) {
            val v: salvo.platform.std.runtime.Dyn = msg!!
            __module_use0_0_.received(idx)
            val _queued: Boolean = salvo.std.runtime.deliverRemote(idx, v, m.from)
            return true
        }
        return false
    }
    if ((f is salvo.Union5.U2<*, *, *, *, *>)) {
        val a: AnswerFrame = ((f as salvo.Union5.U2<*, *, *, *, *>).value as AnswerFrame)
        return salvo.std.runtime.routing.deliverAnswer(a)
    }
    if ((f is salvo.Union5.U3<*, *, *, *, *>)) {
        val g: GrantFrame = ((f as salvo.Union5.U3<*, *, *, *, *>).value as GrantFrame)
        return __module_use0_0_.credited(RemoteRef(node = g.host, actor = g.actor, bits = g.bits), g.to, g.n)
    }
    if ((f is salvo.Union5.U4<*, *, *, *, *>)) {
        val o: OpenFrame = ((f as salvo.Union5.U4<*, *, *, *, *>).value as OpenFrame)
        if (!(__module_use0_0_.accepts(o.to, o.actor, o.bits))) {
            return false
        }
        val idx: Int = (o.actor).toInt()
        var room: Int = (salvo.std.runtime.mailboxRoom(idx) - __module_use0_0_.held(idx))
        if ((room < 1)) {
            room = 1
        }
        __module_use0_0_.grant(idx, salvo.std.runtime.actorPool(idx), o.from, room)
        salvo.std.runtime.routing.flush()
        return true
    }
    if ((f is salvo.Union5.U5<*, *, *, *, *>)) {
        val c: ControlFrame = ((f as salvo.Union5.U5<*, *, *, *, *>).value as ControlFrame)
        var node: Long = c.to
        if ((node == 0L)) {
            node = salvo.std.runtime.routing.hereNode()
        }
        if (!(__module_use0_0_.hosts(node))) {
            return false
        }
        val sink: Int = __module_use0_0_.channelSink(node, c.channel)
        if ((sink < 0)) {
            return false
        }
        val msg: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.routing.controlMessagePlatform_(sink, c.from, c.payload)
        if ((msg != null)) {
            val v: salvo.platform.std.runtime.Dyn = msg!!
            val queued: Boolean = salvo.std.runtime.deliverRemote(sink, v, ((-1)).toLong())
            return queued
        }
        return false
    }
    return false
}

fun deliverAnswer(a: AnswerFrame): Boolean {
    if (!(__module_use0_0_.hosts(a.to))) {
        return false
    }
    if ((a.kind == 0)) {
        if (!(__module_use0_0_.accepts(a.to, a.id, a.bits))) {
            return false
        }
        salvo.std.runtime.answer(salvo.std.runtime.tokenToActor((a.id).toInt(), a.slot), salvo.std.runtime.routing.rawAnswerPlatform_(a.payload))
        return true
    }
    if ((a.kind == 1)) {
        val wid: Int = (a.id).toInt()
        val v: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.routing.decodeWaiterAnswerPlatform_(wid, a.payload)
        if ((v != null)) {
            val value: salvo.platform.std.runtime.Dyn = v!!
            salvo.std.runtime.answer(salvo.std.runtime.tokenToWaiter(wid, a.slot), value)
            return true
        }
        return false
    }
    val t: ExportedTask? = __module_use0_0_.takeTask(a.id)
    if ((t != null)) {
        val task: ExportedTask = t!!
        val v: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.routing.decodeTaskAnswerPlatform_(a.id, a.payload)
        val __destructured__1_: ExportedTask = task
        val pool: Int = __destructured__1_.pool
        val body: salvo.platform.std.runtime.Body = __destructured__1_.body
        if ((v != null)) {
            val value: salvo.platform.std.runtime.Dyn = v!!
            salvo.std.runtime.answer(salvo.std.runtime.mintTaskOn(pool, body), value)
            return true
        }
        salvo.std.runtime.dropBodyPlatform_(body)
    }
    return false
}

fun viewSet(group: Int, members: List<Int>) {
    __module_use0_0_.setView(group, members)
}

fun viewMembers(group: Int): List<Int> {
    val left: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    for (m in salvo.platform.std.core.list.each(__module_use0_0_.viewOf(group))) {
        salvo.std.core.list.addPlatform_(left, m)
    }
    val out: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    while (true) {
        if (!((salvo.std.core.list.sizePlatform_(left) > 0))) {
            break
        }
        var best: Int = 0
        var i: Int = 1
        while (true) {
            if (!((i < salvo.std.core.list.sizePlatform_(left)))) {
                break
            }
            if (salvo.std.runtime.routing.before(salvo.std.runtime.routing.identity(kotlin.run {
                val __pick8_: Int? = salvo.std.core.list.getPlatform_(left, i)
                when {
                    (__pick8_ != null) -> {
                        val __pick8__1_: Int = __pick8_!!
                        __pick8__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:1249:47")
                    }
                }
            }), salvo.std.runtime.routing.identity(kotlin.run {
                val __pick9_: Int? = salvo.std.core.list.getPlatform_(left, best)
                when {
                    (__pick9_ != null) -> {
                        val __pick9__2_: Int = __pick9_!!
                        __pick9__2_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.routing:1250:50")
                    }
                }
            }))) {
                best = i
            }
            i = (i + 1)
        }
        salvo.std.core.list.addPlatform_(out, kotlin.run {
            val __pick10_: Int? = salvo.std.core.list.removeAtPlatform_(left, best)
            when {
                (__pick10_ != null) -> {
                    val __pick10__3_: Int = __pick10_!!
                    __pick10__3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime.routing:1256:43")
                }
            }
        })
    }
    return out.toMutableList()
}

fun before(a: RemoteRef, b: RemoteRef): Boolean {
    if ((a.node != b.node)) {
        return (a.node < b.node)
    }
    return (a.actor <= b.actor)
}

fun viewVersion(group: Int): Long {
    return __module_use0_0_.versionOf(group)
}

fun viewRefresh(group: Int) {
    __module_use0_0_.bump(group)
}

fun viewWait(group: Int, seen: Long, nanos: Long) {
    val me: salvo.platform.std.runtime.Parker = salvo.std.runtime.thisParkerPlatform_()
    val id: Long = __module_use0_0_.addViewWaiter(group, seen, me)
    if ((id < 0L)) {
        return
    }
    salvo.std.runtime.parkNanosPlatform_(me, nanos)
    __module_use0_0_.dropViewWaiter(id)
}

fun hash__RemoteRef_(value: RemoteRef): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.node).hashCode().toLong())
    h = salvo.std.core.compare.mixHash(h, (value.actor).hashCode().toLong())
    h = salvo.std.core.compare.mixHash(h, (value.bits).hashCode().toLong())
    return h
}

fun eq__RemoteRef_RemoteRef_(a: RemoteRef, b: RemoteRef): Boolean {
    if (!(((a.node) == (b.node)))) {
        return false
    }
    if (!(((a.actor) == (b.actor)))) {
        return false
    }
    if (!(((a.bits) == (b.bits)))) {
        return false
    }
    return true
}

fun hash__ControlKey_(value: ControlKey): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.node).hashCode().toLong())
    h = salvo.std.core.compare.mixHash(h, (value.channel).hashCode().toLong())
    return h
}

fun eq__ControlKey_ControlKey_(a: ControlKey, b: ControlKey): Boolean {
    if (!(((a.node) == (b.node)))) {
        return false
    }
    if (!(((a.channel) == (b.channel)))) {
        return false
    }
    return true
}

