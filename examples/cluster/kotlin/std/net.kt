package salvo.std.net

data class NodeEndpoint(
    val host: String,
    val port: Int,
)

object __Codec_NodeEndpoint_ : salvo.WireCodec<NodeEndpoint> {
    override fun enc(v: NodeEndpoint, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.host, out)
        salvo.IntCodec.enc(v.port, out)
    }
    override fun dec(inp: salvo.WireIn): NodeEndpoint = NodeEndpoint(salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun toStr__NodeEndpoint_(e: NodeEndpoint): String {
    return "${e.host}:${e.port}"
}

data class Unreachable(
    val to: NodeEndpoint,
)

object __Codec_Unreachable_ : salvo.WireCodec<Unreachable> {
    override fun enc(v: Unreachable, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.to, out)
    }
    override fun dec(inp: salvo.WireIn): Unreachable = Unreachable(__Codec_NodeEndpoint_.dec(inp))
}

data class WireFailed(
    val to: NodeEndpoint,
    val reason: String,
)

object __Codec_WireFailed_ : salvo.WireCodec<WireFailed> {
    override fun enc(v: WireFailed, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.to, out)
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): WireFailed = WireFailed(__Codec_NodeEndpoint_.dec(inp), salvo.StrCodec.dec(inp))
}


sealed interface NetError {
    val value: Any?
    data class Unreachable(override val value: salvo.std.net.Unreachable) : NetError
    data class WireFailed(override val value: salvo.std.net.WireFailed) : NetError
}

// Factories for the host: one per arm of the union [platform-factory].
object NetErrors {
    fun unreachable(value: Unreachable): NetError = NetError.Unreachable(value)
    fun wireFailed(value: WireFailed): NetError = NetError.WireFailed(value)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr__NetError_(e: NetError): String {
    return when {
        (e is NetError.Unreachable) -> {
            val e__1_: Unreachable = ((e as NetError.Unreachable).value as Unreachable)
            return "unreachable: ${salvo.std.net.toStr__NodeEndpoint_(e__1_.to)}"
        }
        (e is NetError.WireFailed) -> {
            val e__2_: WireFailed = ((e as NetError.WireFailed).value as WireFailed)
            return "wire failed to ${salvo.std.net.toStr__NodeEndpoint_(e__2_.to)}: ${e__2_.reason}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.net:191:5"))
        }
    }
}

interface Inbound {
    fun receiveFrame(from: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes)
    data class ReceiveFrame(
        val from: NodeEndpoint,
        val frame: salvo.platform.std.core.bytes.Bytes,
    )
}

object __Codec_Inbound_ReceiveFrame_ : salvo.WireCodec<Inbound.ReceiveFrame> {
    override fun enc(v: Inbound.ReceiveFrame, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.from, out)
        salvo.BytesCodec.enc(v.frame, out)
    }
    override fun dec(inp: salvo.WireIn): Inbound.ReceiveFrame = Inbound.ReceiveFrame(__Codec_NodeEndpoint_.dec(inp), salvo.BytesCodec.dec(inp))
}

class __Mon_Inbound_(
    private val inner: Inbound,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Inbound {
    override fun receiveFrame(from: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.receiveFrame(from, frame) } finally { lock.unlock() }
    }
}

interface Transport {
    fun listen(at: NodeEndpoint, sink: Int): salvo.std.core.result.Result<Unit, NetError>
    fun unlisten(at: NodeEndpoint)
    fun deliver(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Unit, NetError>
    fun localEndpoint(): NodeEndpoint
}

class __Mon_Transport_(
    private val inner: Transport,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Transport {
    override fun listen(at: NodeEndpoint, sink: Int): salvo.std.core.result.Result<Unit, NetError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.listen(at, sink) } finally { lock.unlock() }
    }
    override fun unlisten(at: NodeEndpoint) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.unlisten(at) } finally { lock.unlock() }
    }
    override fun deliver(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Unit, NetError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.deliver(to, frame) } finally { lock.unlock() }
    }
    override fun localEndpoint(): NodeEndpoint {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.localEndpoint() } finally { lock.unlock() }
    }
}

interface TransportPlatform {
    fun listen(at: NodeEndpoint, sink: Int): salvo.std.core.result.Result<Unit, NetError>
    fun unlisten(at: NodeEndpoint)
    fun deliver(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Unit, NetError>
    fun localEndpoint(): NodeEndpoint
}

open class __Platform_Transport_(private val impl: TransportPlatform) : Transport {
    override fun listen(at: NodeEndpoint, sink: Int): salvo.std.core.result.Result<Unit, NetError> = impl.listen(at, sink)
    override fun unlisten(at: NodeEndpoint) = impl.unlisten(at)
    override fun deliver(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Unit, NetError> = impl.deliver(to, frame)
    override fun localEndpoint(): NodeEndpoint = impl.localEndpoint()
}

// Factories for the host: one per arm of the union [platform-factory].
object Listen {
    fun ok(value: Unit): salvo.std.core.result.Result<Unit, NetError> = salvo.std.core.result.Result.Ok<Unit, NetError>(value)
    fun err(value: NetError): salvo.std.core.result.Result<Unit, NetError> = salvo.std.core.result.Result.Err<Unit, NetError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object Deliver {
    fun ok(value: Unit): salvo.std.core.result.Result<Unit, NetError> = salvo.std.core.result.Result.Ok<Unit, NetError>(value)
    fun err(value: NetError): salvo.std.core.result.Result<Unit, NetError> = salvo.std.core.result.Result.Err<Unit, NetError>(value)
}

data class NodeId(
    val value: Long,
)

object __Codec_NodeId_ : salvo.WireCodec<NodeId> {
    override fun enc(v: NodeId, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): NodeId = NodeId(salvo.LongCodec.dec(inp))
}

fun thisNode(): NodeId {
    return NodeId(value = salvo.std.runtime.routing.hereNode())
}

fun newNode(): NodeId {
    return NodeId(value = salvo.std.runtime.routing.newNode())
}

fun poolAt(node: NodeId, size: Int): Int {
    return (salvo.std.runtime.routing.poolAt(node.value, size))
}

fun addRoute(node: NodeId, at: NodeEndpoint) {
    salvo.std.runtime.routing.route(node.value, salvo.salvoEncode(at, __Codec_NodeEndpoint_))
}

fun routeFrames(out: Int) {
    salvo.std.net.bindOutboundPlatform_(salvo.std.runtime.routing.hereNode(), (out), ::forwardFrame)
    salvo.std.runtime.routing.outboundBound()
}

fun forwardFrame(out: Int, to: salvo.platform.std.core.bytes.Bytes, frame: salvo.platform.std.core.bytes.Bytes) {
    val __subject__1_: NodeEndpoint? = salvo.salvoDecode(to, __Codec_NodeEndpoint_)
    if ((__subject__1_ != null)) {
        val ep: NodeEndpoint = __subject__1_!!
        val sending: Int = (out)
        salvo.SalvoSched.sendWire(sending, __Msg_Outbound_.SendFrame(ep, frame), __PROTO_Outbound_, __Codec___Msg_Outbound__)
    }
}

fun bindOutboundPlatform_(node: Long, out: Int, hook: (Int, salvo.platform.std.core.bytes.Bytes, salvo.platform.std.core.bytes.Bytes) -> Unit) = salvo.platform.std.net.bindOutbound(node, out, hook)

fun deliverFrame(data: salvo.platform.std.core.bytes.Bytes): Boolean {
    return salvo.std.runtime.routing.deliver(data)
}

fun credits(a: Int): Int? {
    val c: Int? = salvo.std.runtime.routing.credits((a))
    if ((c == null)) {
        return null
    }
    val c__1_: Int = c!!
    if ((c__1_ < 0)) {
        return 0
    }
    val c__2_: Int = c!!
    return c__2_
}

interface Outbound {
    fun sendFrame(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes)
    data class SendFrame(
        val to: NodeEndpoint,
        val frame: salvo.platform.std.core.bytes.Bytes,
    )
}

object __Codec_Outbound_SendFrame_ : salvo.WireCodec<Outbound.SendFrame> {
    override fun enc(v: Outbound.SendFrame, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.to, out)
        salvo.BytesCodec.enc(v.frame, out)
    }
    override fun dec(inp: salvo.WireIn): Outbound.SendFrame = Outbound.SendFrame(__Codec_NodeEndpoint_.dec(inp), salvo.BytesCodec.dec(inp))
}

class __Mon_Outbound_(
    private val inner: Outbound,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Outbound {
    override fun sendFrame(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.sendFrame(to, frame) } finally { lock.unlock() }
    }
}

class Sending(private val __dep0_: Transport) : Outbound {
    val __mailboxCapacity_: Int = 256
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Sending_> = kotlin.collections.mutableMapOf()
    override fun sendFrame(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        val _sent: salvo.std.core.result.Result<Unit, NetError> = __dep0_.deliver(to, frame)
    }
}

class __Actor_Sending_(private val handler: Sending) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.std.net.__dispatch_Sending_Outbound_(handler, msg as __Msg_Outbound_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Sending_.SendFrame -> handler.sendFrame(c.to, value as salvo.platform.std.core.bytes.Bytes)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Sending_.SendFrame -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BytesCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Outbound_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Outbound__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Receiving : Inbound {
    val __mailboxCapacity_: Int = 256
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Receiving_> = kotlin.collections.mutableMapOf()
    override fun receiveFrame(from: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        val _delivered: Boolean = salvo.std.net.deliverFrame(frame)
    }
}

class __Actor_Receiving_(private val handler: Receiving) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.std.net.__dispatch_Receiving_Inbound_(handler, msg as __Msg_Inbound_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Receiving_.ReceiveFrame -> handler.receiveFrame(c.from, value as salvo.platform.std.core.bytes.Bytes)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Receiving_.ReceiveFrame -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BytesCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Inbound_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Inbound__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

fun connected(): Boolean {
    return salvo.std.runtime.routing.connected()
}

fun connect__NodeEndpoint_(transport_: Transport, me: NodeEndpoint): Boolean {
    return salvo.std.net.connect__NodeEndpoint_Pool_(transport_, me, salvo.std.core.actor.pool(1))
}

fun connect__NodeEndpoint_Pool_(transport_: Transport, me: NodeEndpoint, on: Int): Boolean {
    if (salvo.std.net.connected()) {
        return false
    }
    val sending: Int = kotlin.run { val __h_ = Sending(transport_); val __a_ = salvo.SalvoSched.spawn(on, __h_.__mailboxCapacity_, __Actor_Sending_(__h_), __Actor_Sending_.__DECODE_); __a_ }
    val receiving: Int = kotlin.run { val __h_ = Receiving(); val __a_ = salvo.SalvoSched.spawn(on, __h_.__mailboxCapacity_, __Actor_Receiving_(__h_), __Actor_Receiving_.__DECODE_); __a_ }
    salvo.std.net.routeFrames(sending)
    val _listening: salvo.std.core.result.Result<Unit, NetError> = transport_.listen(me, receiving)
    salvo.std.net.addRoute(salvo.std.net.thisNode(), me)
    return true
}

data class Node(
    val id: NodeId,
    val at: NodeEndpoint,
)

object __Codec_Node_ : salvo.WireCodec<Node> {
    override fun enc(v: Node, out: salvo.WireOut) {
        __Codec_NodeId_.enc(v.id, out)
        __Codec_NodeEndpoint_.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): Node = Node(__Codec_NodeId_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
}

interface NodeGroup {
    fun members(out: salvo.SalvoReply)
    fun subscribe(w: Int)
    fun leave()
    data class Members(
        val out: salvo.SalvoReply,
    )
    data class Subscribe(
        val w: Int,
    )
    class Leave
}

object __Codec_NodeGroup_Members_ : salvo.WireCodec<NodeGroup.Members> {
    override fun enc(v: NodeGroup.Members, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): NodeGroup.Members = NodeGroup.Members(salvo.ReplyCodec.dec(inp))
}

object __Codec_NodeGroup_Subscribe_ : salvo.WireCodec<NodeGroup.Subscribe> {
    override fun enc(v: NodeGroup.Subscribe, out: salvo.WireOut) {
        salvo.EffCodec.enc(v.w, out)
    }
    override fun dec(inp: salvo.WireIn): NodeGroup.Subscribe = NodeGroup.Subscribe(salvo.EffCodec.dec(inp))
}

object __Codec_NodeGroup_Leave_ : salvo.WireCodec<NodeGroup.Leave> {
    override fun enc(v: NodeGroup.Leave, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): NodeGroup.Leave = NodeGroup.Leave()
}

class __Mon_NodeGroup_(
    private val inner: NodeGroup,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : NodeGroup {
    override fun members(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.members(out) } finally { lock.unlock() }
    }
    override fun subscribe(w: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.subscribe(w) } finally { lock.unlock() }
    }
    override fun leave() {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.leave() } finally { lock.unlock() }
    }
}

interface NodeGroupWatcher {
    fun joined(n: Node)
    fun left(n: Node, why: String)
    data class Joined(
        val n: Node,
    )
    data class Left(
        val n: Node,
        val why: String,
    )
}

object __Codec_NodeGroupWatcher_Joined_ : salvo.WireCodec<NodeGroupWatcher.Joined> {
    override fun enc(v: NodeGroupWatcher.Joined, out: salvo.WireOut) {
        __Codec_Node_.enc(v.n, out)
    }
    override fun dec(inp: salvo.WireIn): NodeGroupWatcher.Joined = NodeGroupWatcher.Joined(__Codec_Node_.dec(inp))
}

object __Codec_NodeGroupWatcher_Left_ : salvo.WireCodec<NodeGroupWatcher.Left> {
    override fun enc(v: NodeGroupWatcher.Left, out: salvo.WireOut) {
        __Codec_Node_.enc(v.n, out)
        salvo.StrCodec.enc(v.why, out)
    }
    override fun dec(inp: salvo.WireIn): NodeGroupWatcher.Left = NodeGroupWatcher.Left(__Codec_Node_.dec(inp), salvo.StrCodec.dec(inp))
}

class __Mon_NodeGroupWatcher_(
    private val inner: NodeGroupWatcher,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : NodeGroupWatcher {
    override fun joined(n: Node) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.joined(n) } finally { lock.unlock() }
    }
    override fun left(n: Node, why: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.left(n, why) } finally { lock.unlock() }
    }
}

data class Hello(
    val group: String,
    val at: NodeEndpoint,
    val protocols: List<kotlin.Pair<String, String>>,
)

object __Codec_Hello_ : salvo.WireCodec<Hello> {
    override fun enc(v: Hello, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.group, out)
        __Codec_NodeEndpoint_.enc(v.at, out)
        salvo.ListCodec(salvo.PairCodec(salvo.StrCodec, salvo.StrCodec)).enc(v.protocols, out)
    }
    override fun dec(inp: salvo.WireIn): Hello = Hello(salvo.StrCodec.dec(inp), __Codec_NodeEndpoint_.dec(inp), salvo.ListCodec(salvo.PairCodec(salvo.StrCodec, salvo.StrCodec)).dec(inp))
}

data class Ack(
    val group: String,
    val at: NodeEndpoint,
    val protocols: List<kotlin.Pair<String, String>>,
)

object __Codec_Ack_ : salvo.WireCodec<Ack> {
    override fun enc(v: Ack, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.group, out)
        __Codec_NodeEndpoint_.enc(v.at, out)
        salvo.ListCodec(salvo.PairCodec(salvo.StrCodec, salvo.StrCodec)).enc(v.protocols, out)
    }
    override fun dec(inp: salvo.WireIn): Ack = Ack(salvo.StrCodec.dec(inp), __Codec_NodeEndpoint_.dec(inp), salvo.ListCodec(salvo.PairCodec(salvo.StrCodec, salvo.StrCodec)).dec(inp))
}

class Leaving

object __Codec_Leaving_ : salvo.WireCodec<Leaving> {
    override fun enc(v: Leaving, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Leaving = Leaving()
}

data class Intro(
    val peers: List<NodeEndpoint>,
)

object __Codec_Intro_ : salvo.WireCodec<Intro> {
    override fun enc(v: Intro, out: salvo.WireOut) {
        salvo.ListCodec(__Codec_NodeEndpoint_).enc(v.peers, out)
    }
    override fun dec(inp: salvo.WireIn): Intro = Intro(salvo.ListCodec(__Codec_NodeEndpoint_).dec(inp))
}


sealed interface Handshake {
    val value: Any?
    data class Hello(override val value: salvo.std.net.Hello) : Handshake
    data class Ack(override val value: salvo.std.net.Ack) : Handshake
    data class Leaving(override val value: salvo.std.net.Leaving) : Handshake
    data class Intro(override val value: salvo.std.net.Intro) : Handshake
}

fun sendControl(to: NodeId, channel: String, payload: salvo.platform.std.core.bytes.Bytes) {
    salvo.std.runtime.routing.sendControl(to.value, channel, payload)
}

fun nodeLeft(node: NodeId) {
    salvo.std.runtime.routing.nodeLeft(node.value)
}

fun setPeerProtocols(node: NodeId, table: List<kotlin.Pair<String, String>>) {
    salvo.std.runtime.routing.setPeerProtocols(node.value, table)
}

fun peerProtocol(node: NodeId, protocol: String): String? {
    return salvo.std.runtime.routing.peerProtocol(node.value, protocol)
}

fun helloFrame(transport_: Transport, group: String): salvo.platform.std.core.bytes.Bytes {
    val hello: Handshake = Handshake.Hello(Hello(group = group, at = transport_.localEndpoint(), protocols = salvo.std.runtime.routing.localProtocols()))
    return salvo.std.runtime.routing.controlFrame("", salvo.salvoEncode(hello, salvo.unions.salvo_std_net_HandshakeCodec()))
}

data class PeerHello(
    val node: NodeId,
    val at: NodeEndpoint,
)

object __Codec_PeerHello_ : salvo.WireCodec<PeerHello> {
    override fun enc(v: PeerHello, out: salvo.WireOut) {
        __Codec_NodeId_.enc(v.node, out)
        __Codec_NodeEndpoint_.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): PeerHello = PeerHello(__Codec_NodeId_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
}

data class PeerGone(
    val node: NodeId,
)

object __Codec_PeerGone_ : salvo.WireCodec<PeerGone> {
    override fun enc(v: PeerGone, out: salvo.WireOut) {
        __Codec_NodeId_.enc(v.node, out)
    }
    override fun dec(inp: salvo.WireIn): PeerGone = PeerGone(__Codec_NodeId_.dec(inp))
}

data class PeerIntro(
    val peers: List<NodeEndpoint>,
)

object __Codec_PeerIntro_ : salvo.WireCodec<PeerIntro> {
    override fun enc(v: PeerIntro, out: salvo.WireOut) {
        salvo.ListCodec(__Codec_NodeEndpoint_).enc(v.peers, out)
    }
    override fun dec(inp: salvo.WireIn): PeerIntro = PeerIntro(salvo.ListCodec(__Codec_NodeEndpoint_).dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun handshake(transport_: Transport, group: String, from: NodeId, data: salvo.platform.std.core.bytes.Bytes): HandshakeReply? {
    val msg: Handshake? = salvo.salvoDecode(data, salvo.unions.salvo_std_net_HandshakeCodec())
    return when {
        (msg is Handshake.Hello) -> {
            val msg__1_: Hello = ((msg as Handshake.Hello).value as Hello)
            if (!(((msg__1_.group) == (group)))) {
                return null
            }
            salvo.std.net.addRoute(from, msg__1_.at)
            salvo.std.net.setPeerProtocols(from, msg__1_.protocols)
            val ack: Handshake = Handshake.Ack(Ack(group = group, at = transport_.localEndpoint(), protocols = salvo.std.runtime.routing.localProtocols()))
            salvo.std.net.sendControl(from, "", salvo.salvoEncode(ack, salvo.unions.salvo_std_net_HandshakeCodec()))
            return HandshakeReply.PeerHello(PeerHello(node = from, at = msg__1_.at))
        }
        (msg is Handshake.Ack) -> {
            val msg__2_: Ack = ((msg as Handshake.Ack).value as Ack)
            if (!(((msg__2_.group) == (group)))) {
                return null
            }
            salvo.std.net.addRoute(from, msg__2_.at)
            salvo.std.net.setPeerProtocols(from, msg__2_.protocols)
            return HandshakeReply.PeerHello(PeerHello(node = from, at = msg__2_.at))
        }
        (msg is Handshake.Leaving) -> {
            val msg__3_: Leaving = ((msg as Handshake.Leaving).value as Leaving)
            salvo.std.net.nodeLeft(from)
            return HandshakeReply.PeerGone(PeerGone(node = from))
        }
        (msg is Handshake.Intro) -> {
            val msg__4_: Intro = ((msg as Handshake.Intro).value as Intro)
            return HandshakeReply.PeerIntro(PeerIntro(peers = msg__4_.peers))
        }
        (msg == null) -> {
            return null
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.net:761:5"))
        }
    }
}

fun introduce(node: NodeId, peers: List<NodeEndpoint>) {
    val intro: Handshake = Handshake.Intro(Intro(peers = peers))
    salvo.std.net.sendControl(node, "", salvo.salvoEncode(intro, salvo.unions.salvo_std_net_HandshakeCodec()))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun leaveGroup(known: salvo.platform.std.core.map.Map<NodeId, Node>) {
    val __pass__1_: salvo.std.core.map.MapKeyIter<NodeId> = salvo.std.core.map.keys(known)
    while (true) {
        val __step__2_: salvo.Union2<NodeId, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: NodeId = ((__step__2_ as salvo.Union2.U1<*, *>).value as NodeId)
                val id: NodeId = __emitted__3_
                val leaving: Handshake = Handshake.Leaving(Leaving())
                salvo.std.net.sendControl(id, "", salvo.salvoEncode(leaving, salvo.unions.salvo_std_net_HandshakeCodec()))
            }
            else -> {
                break
            }
        }
    }
}

class StaticNodeGroup(private val name: String, private val all: List<NodeEndpoint>, private val __dep0_: Transport) : NodeGroup {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_StaticNodeGroup_> = kotlin.collections.mutableMapOf()
    var known: salvo.platform.std.core.map.MutMap<NodeId, Node> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<NodeId, Node>>(), { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
    var watchers: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    fun init() {
        val me: NodeEndpoint = __dep0_.localEndpoint()
        val _connected: Boolean = salvo.std.net.connect__NodeEndpoint_(__dep0_, me)
        salvo.SalvoSched.watchControl("", __addr_!!) { __n_, __d_ -> __Priv_StaticNodeGroup_.Control(NodeId(__n_), salvo.SalvoBytes(__d_)) }
        for (e in salvo.platform.std.core.list.each(all)) {
            if (!(salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(e, me))) {
                val _sent: salvo.std.core.result.Result<Unit, NetError> = __dep0_.deliver(e, salvo.std.net.helloFrame(__dep0_, name))
            }
        }
    }
    override fun members(out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, salvo.std.net.knownNodes(known), salvo.ListCodec(__Codec_Node_))
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun subscribe(w: Int) {
        val __pass__1_: salvo.std.core.map.MapKeyIter<NodeId> = salvo.std.core.map.keys(known)
        while (true) {
            val __step__2_: salvo.Union2<NodeId, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
            when {
                (__step__2_ is salvo.Union2.U1<*, *>) -> {
                    val __emitted__3_: NodeId = ((__step__2_ as salvo.Union2.U1<*, *>).value as NodeId)
                    val id: NodeId = __emitted__3_
                    val n: Node? = salvo.std.core.map.getPlatform_(known, id, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                    if (!((n == null))) {
                        val n__4_: Node = n!!
                        salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Joined(n__4_), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                    }
                }
                else -> {
                    break
                }
            }
        }
        salvo.std.core.list.addPlatform_(watchers, w)
    }
    override fun leave() {
        salvo.std.net.leaveGroup(known)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    fun control(from: NodeId, data: salvo.platform.std.core.bytes.Bytes) {
        val event: HandshakeReply? = salvo.std.net.handshake(__dep0_, name, from, data)
        when {
            (event is HandshakeReply.PeerHello) -> {
                val event__1_: PeerHello = ((event as HandshakeReply.PeerHello).value as PeerHello)
                if (salvo.std.core.map.containsKeyPlatform_(known, event__1_.node, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })) {
                    return
                }
                val n: Node = Node(id = event__1_.node, at = event__1_.at)
                salvo.std.core.map.putPlatform_(known, event__1_.node, n, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Joined(n), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                }
            }
            (event is HandshakeReply.PeerGone) -> {
                val event__2_: PeerGone = ((event as HandshakeReply.PeerGone).value as PeerGone)
                val n: Node? = salvo.std.core.map.removePlatform_(known, event__2_.node, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                if ((n == null)) {
                    return
                }
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    val n__3_: Node = n!!
                    salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Left(n__3_, "left"), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                }
            }
            (event is HandshakeReply.PeerIntro) -> {
                val event__4_: PeerIntro = ((event as HandshakeReply.PeerIntro).value as PeerIntro)
            }
            (event == null) -> {
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.net:888:9"))
            }
        }
    }
}

class __Actor_StaticNodeGroup_(private val handler: StaticNodeGroup) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_NodeGroup_ -> salvo.std.net.__dispatch_StaticNodeGroup_NodeGroup_(handler, msg)
            is __Priv_StaticNodeGroup_ -> salvo.std.net.__dispatch_priv_StaticNodeGroup_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_StaticNodeGroup_.Members -> handler.members(value as salvo.SalvoReply)
            is __Cont_StaticNodeGroup_.Subscribe -> handler.subscribe(value as Int)
            is __Cont_StaticNodeGroup_.Control -> handler.control(c.from, value as salvo.platform.std.core.bytes.Bytes)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_StaticNodeGroup_.Members -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_StaticNodeGroup_.Subscribe -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_StaticNodeGroup_.Control -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BytesCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_NodeGroup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_NodeGroup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun knownNodes(known: salvo.platform.std.core.map.Map<NodeId, Node>): List<Node> {
    val allKnown: salvo.platform.std.core.list.MutList<Node> = mutableListOf<Node>()
    val __pass__1_: salvo.std.core.map.MapKeyIter<NodeId> = salvo.std.core.map.keys(known)
    while (true) {
        val __step__2_: salvo.Union2<NodeId, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: NodeId = ((__step__2_ as salvo.Union2.U1<*, *>).value as NodeId)
                val id: NodeId = __emitted__3_
                val n: Node? = salvo.std.core.map.getPlatform_(known, id, ::hash__NodeId_, ::eq__NodeId_NodeId_)
                if (!((n == null))) {
                    val n__4_: Node = n!!
                    salvo.std.core.list.addPlatform_(allKnown, n__4_)
                }
            }
            else -> {
                break
            }
        }
    }
    return allKnown
}

class GossipNodeGroup(private val name: String, private val seeds: List<NodeEndpoint>, private val __dep0_: Transport) : NodeGroup {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_GossipNodeGroup_> = kotlin.collections.mutableMapOf()
    var known: salvo.platform.std.core.map.MutMap<NodeId, Node> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<NodeId, Node>>(), { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
    var dialed: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var watchers: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    fun init() {
        val me: NodeEndpoint = __dep0_.localEndpoint()
        val _connected: Boolean = salvo.std.net.connect__NodeEndpoint_(__dep0_, me)
        salvo.SalvoSched.watchControl("", __addr_!!) { __n_, __d_ -> __Priv_GossipNodeGroup_.Control(NodeId(__n_), salvo.SalvoBytes(__d_)) }
        for (e in salvo.platform.std.core.list.each(seeds)) {
            salvo.std.net.dial(__dep0_, dialed, name, e)
        }
    }
    override fun members(out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, salvo.std.net.knownNodes(known), salvo.ListCodec(__Codec_Node_))
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun subscribe(w: Int) {
        val __pass__1_: salvo.std.core.map.MapKeyIter<NodeId> = salvo.std.core.map.keys(known)
        while (true) {
            val __step__2_: salvo.Union2<NodeId, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
            when {
                (__step__2_ is salvo.Union2.U1<*, *>) -> {
                    val __emitted__3_: NodeId = ((__step__2_ as salvo.Union2.U1<*, *>).value as NodeId)
                    val id: NodeId = __emitted__3_
                    val n: Node? = salvo.std.core.map.getPlatform_(known, id, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                    if (!((n == null))) {
                        val n__4_: Node = n!!
                        salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Joined(n__4_), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                    }
                }
                else -> {
                    break
                }
            }
        }
        salvo.std.core.list.addPlatform_(watchers, w)
    }
    override fun leave() {
        salvo.std.net.leaveGroup(known)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    fun control(from: NodeId, data: salvo.platform.std.core.bytes.Bytes) {
        val event: HandshakeReply? = salvo.std.net.handshake(__dep0_, name, from, data)
        when {
            (event is HandshakeReply.PeerHello) -> {
                val event__1_: PeerHello = ((event as HandshakeReply.PeerHello).value as PeerHello)
                if (salvo.std.core.map.containsKeyPlatform_(known, event__1_.node, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })) {
                    return
                }
                val others: salvo.platform.std.core.list.MutList<NodeEndpoint> = mutableListOf<NodeEndpoint>()
                val __pass__2_: salvo.std.core.map.MapKeyIter<NodeId> = salvo.std.core.map.keys(known)
                while (true) {
                    val __step__3_: salvo.Union2<NodeId, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__2_)
                    when {
                        (__step__3_ is salvo.Union2.U1<*, *>) -> {
                            val __emitted__4_: NodeId = ((__step__3_ as salvo.Union2.U1<*, *>).value as NodeId)
                            val id: NodeId = __emitted__4_
                            val n: Node? = salvo.std.core.map.getPlatform_(known, id, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                            if (!((n == null))) {
                                val n__5_: Node = n!!
                                salvo.std.core.list.addPlatform_(others, n__5_.at)
                            }
                            salvo.std.net.introduce(id, salvo.std.core.list.List__T_TArray_(event__1_.at, mutableListOf<NodeEndpoint>()))
                        }
                        else -> {
                            break
                        }
                    }
                }
                salvo.std.net.introduce(event__1_.node, others)
                salvo.std.core.set.addPlatform_(dialed, salvo.std.net.toStr__NodeEndpoint_(event__1_.at), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                val n: Node = Node(id = event__1_.node, at = event__1_.at)
                salvo.std.core.map.putPlatform_(known, event__1_.node, n, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Joined(n), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                }
            }
            (event is HandshakeReply.PeerGone) -> {
                val event__6_: PeerGone = ((event as HandshakeReply.PeerGone).value as PeerGone)
                val n: Node? = salvo.std.core.map.removePlatform_(known, event__6_.node, { __a0_ -> salvo.std.net.hash__NodeId_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeId_NodeId_(__a0_, __a1_) })
                if ((n == null)) {
                    return
                }
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    val n__7_: Node = n!!
                    salvo.SalvoSched.sendWire(w, __Msg_NodeGroupWatcher_.Left(n__7_, "left"), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
                }
            }
            (event is HandshakeReply.PeerIntro) -> {
                val event__8_: PeerIntro = ((event as HandshakeReply.PeerIntro).value as PeerIntro)
                for (e in salvo.platform.std.core.list.each(event__8_.peers)) {
                    salvo.std.net.dial(__dep0_, dialed, name, e)
                }
            }
            (event == null) -> {
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.net:998:9"))
            }
        }
    }
}

class __Actor_GossipNodeGroup_(private val handler: GossipNodeGroup) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_NodeGroup_ -> salvo.std.net.__dispatch_GossipNodeGroup_NodeGroup_(handler, msg)
            is __Priv_GossipNodeGroup_ -> salvo.std.net.__dispatch_priv_GossipNodeGroup_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_GossipNodeGroup_.Members -> handler.members(value as salvo.SalvoReply)
            is __Cont_GossipNodeGroup_.Subscribe -> handler.subscribe(value as Int)
            is __Cont_GossipNodeGroup_.Control -> handler.control(c.from, value as salvo.platform.std.core.bytes.Bytes)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_GossipNodeGroup_.Members -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_GossipNodeGroup_.Subscribe -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_GossipNodeGroup_.Control -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BytesCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_NodeGroup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_NodeGroup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun dial(transport_: Transport, dialed: salvo.platform.std.core.set.MutSet<String>, group: String, e: NodeEndpoint) {
    if ((salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(e, transport_.localEndpoint()) || salvo.std.core.set.containsPlatform_(dialed, salvo.std.net.toStr__NodeEndpoint_(e), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
        return
    }
    salvo.std.core.set.addPlatform_(dialed, salvo.std.net.toStr__NodeEndpoint_(e), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val sent: salvo.std.core.result.Result<Unit, NetError> = transport_.deliver(e, salvo.std.net.helloFrame(transport_, group))
    if ((sent is salvo.std.core.result.Result.Err<*, *>)) {
        val sent__1_: NetError = ((sent as salvo.std.core.result.Result.Err<*, *>).value as NetError)
        val _forgot: Boolean = salvo.std.core.set.removePlatform_(dialed, salvo.std.net.toStr__NodeEndpoint_(e), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
}

data class Protocol(
    val name: String,
    val hash: String,
)

object __Codec_Protocol_ : salvo.WireCodec<Protocol> {
    override fun enc(v: Protocol, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
        salvo.StrCodec.enc(v.hash, out)
    }
    override fun dec(inp: salvo.WireIn): Protocol = Protocol(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

interface ActorGroup {
    fun join(member: Int)
    fun leave(member: Int)
    fun members(out: salvo.SalvoReply)
    fun subscribe(w: Int)
    fun refresh()
}

class __Mon_ActorGroup_(
    private val inner: ActorGroup,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : ActorGroup {
    override fun join(member: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.join(member) } finally { lock.unlock() }
    }
    override fun leave(member: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.leave(member) } finally { lock.unlock() }
    }
    override fun members(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.members(out) } finally { lock.unlock() }
    }
    override fun subscribe(w: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.subscribe(w) } finally { lock.unlock() }
    }
    override fun refresh() {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.refresh() } finally { lock.unlock() }
    }
}

interface ActorGroupWatcher {
    fun joined(member: Int)
    fun left(member: Int)
}

class __Mon_ActorGroupWatcher_(
    private val inner: ActorGroupWatcher,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : ActorGroupWatcher {
    override fun joined(member: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.joined(member) } finally { lock.unlock() }
    }
    override fun left(member: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.left(member) } finally { lock.unlock() }
    }
}

fun shareMembers(name: String, hash: String, node: NodeId, members: List<Int>) {
    salvo.std.net.sendControl(node, name, salvo.salvoEncode(kotlin.Pair(hash, members), salvo.PairCodec(salvo.StrCodec, salvo.ListCodec(salvo.EffCodec))))
}

fun pending(a: Int): Int {
    return salvo.std.runtime.routing.pending((a))
}

fun actorGroup__Eff_(nodes: Int, protocol: () -> Protocol): Int {
    val proto: Protocol = protocol()
    val name: String = proto.name
    return salvo.std.net.actorGroup__Str_Eff_(name, nodes, protocol)
}

fun actorGroup__Str_Eff_(name: String, nodes: Int, protocol: () -> Protocol): Int {
    val __destructured__1_: kotlin.Pair<Int, Int> = kotlin.run { val __h_ = ActorGrouping(name = name, proto = protocol()); val __a_ = salvo.SalvoSched.spawn(salvo.std.core.actor.pool(1), __h_.__mailboxCapacity_, __Actor_ActorGrouping_(__h_), __Actor_ActorGrouping_.__DECODE_); salvo.SalvoSched.send(__a_, __Priv_ActorGrouping_.Init); kotlin.Pair(__a_, __a_) }
    val group: Int = __destructured__1_.first
    val watcher: Int = __destructured__1_.second
    salvo.SalvoSched.sendWire(nodes, __Msg_NodeGroup_.Subscribe(watcher), __PROTO_NodeGroup_, __Codec___Msg_NodeGroup__)
    return group
}

fun join(group: Int, member: Int) {
    salvo.SalvoSched.sendWire(group, __Msg_ActorGroup_.Join(member), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
}

class ActorGrouping(private val name: String, private val proto: Protocol) : ActorGroup, NodeGroupWatcher {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_ActorGrouping_> = kotlin.collections.mutableMapOf()
    var all: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    var peers: salvo.platform.std.core.list.MutList<NodeId> = mutableListOf<NodeId>()
    var watchers: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    fun init() {
        salvo.SalvoSched.watchControl(name, __addr_!!) { __n_, __d_ -> __Priv_ActorGrouping_.Control(NodeId(__n_), salvo.SalvoBytes(__d_)) }
    }
    override fun join(member: Int) {
        if (!(salvo.std.net.admit(all, member))) {
            return
        }
        salvo.std.net.mirror(__addr_!!, all)
        for (w in salvo.platform.std.core.list.each(watchers)) {
            salvo.SalvoSched.sendWire(w, __Msg_ActorGroupWatcher_.Joined(member), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
        }
        for (p in salvo.platform.std.core.list.each(peers)) {
            salvo.std.net.shareMembers(name, proto.hash, p, salvo.std.core.list.List__T_TArray_(member, mutableListOf<Int>()))
        }
    }
    override fun leave(member: Int) {
        if (!(salvo.std.net.withdraw(all, member))) {
            return
        }
        salvo.std.net.mirror(__addr_!!, all)
        for (w in salvo.platform.std.core.list.each(watchers)) {
            salvo.SalvoSched.sendWire(w, __Msg_ActorGroupWatcher_.Left(member), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
        }
    }
    override fun joined(n: Node) {
        salvo.std.net.shareMembers(name, proto.hash, n.id, all)
    }
    override fun left(n: Node, why: String) {
        val gone: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
        for (m in salvo.platform.std.core.list.each(all)) {
            if (salvo.std.net.eq__NodeId_NodeId_(salvo.std.net.nodeOf(m), n.id)) {
                salvo.std.core.list.addPlatform_(gone, m)
            }
        }
        for (m in salvo.platform.std.core.list.each(gone)) {
            if (salvo.std.net.withdraw(all, m)) {
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    salvo.SalvoSched.sendWire(w, __Msg_ActorGroupWatcher_.Left(m), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
                }
            }
        }
        if ((salvo.std.core.list.sizePlatform_(gone) > 0)) {
            salvo.std.net.mirror(__addr_!!, all)
        }
    }
    override fun members(out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, all.toMutableList(), salvo.ListCodec(salvo.EffCodec))
    }
    override fun refresh() {
        salvo.std.net.viewRefresh(__addr_!!)
    }
    override fun subscribe(w: Int) {
        salvo.std.core.list.addPlatform_(watchers, w)
    }
    fun control(from: NodeId, data: salvo.platform.std.core.bytes.Bytes) {
        val got: kotlin.Pair<String, List<Int>>? = salvo.salvoDecode(data, salvo.PairCodec(salvo.StrCodec, salvo.ListCodec(salvo.EffCodec)))
        if ((got == null)) {
            return
        }
        val got__1_: kotlin.Pair<String, List<Int>> = got!!
        if (!(((got__1_.first) == (proto.hash)))) {
            return
        }
        if (!(salvo.std.net.containsNode(peers, from))) {
            salvo.std.core.list.addPlatform_(peers, from)
            salvo.std.net.shareMembers(name, proto.hash, from, all)
        }
        var changed: Boolean = false
        val got__2_: kotlin.Pair<String, List<Int>> = got!!
        for (m in salvo.platform.std.core.list.each(got__2_.second)) {
            if (salvo.std.net.admit(all, m)) {
                changed = true
                for (w in salvo.platform.std.core.list.each(watchers)) {
                    salvo.SalvoSched.sendWire(w, __Msg_ActorGroupWatcher_.Joined(m), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
                }
            }
        }
        if (changed) {
            salvo.std.net.mirror(__addr_!!, all)
        }
    }
}

class __Actor_ActorGrouping_(private val handler: ActorGrouping) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_ActorGroup_ -> salvo.std.net.__dispatch_ActorGrouping_ActorGroup_(handler, msg)
            is __Msg_NodeGroupWatcher_ -> salvo.std.net.__dispatch_ActorGrouping_NodeGroupWatcher_(handler, msg)
            is __Priv_ActorGrouping_ -> salvo.std.net.__dispatch_priv_ActorGrouping_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_ActorGrouping_.Join -> handler.join(value as Int)
            is __Cont_ActorGrouping_.Leave -> handler.leave(value as Int)
            is __Cont_ActorGrouping_.Members -> handler.members(value as salvo.SalvoReply)
            is __Cont_ActorGrouping_.Subscribe -> handler.subscribe(value as Int)
            is __Cont_ActorGrouping_.Joined -> handler.joined(value as Node)
            is __Cont_ActorGrouping_.Left -> handler.left(c.n, value as String)
            is __Cont_ActorGrouping_.Control -> handler.control(c.from, value as salvo.platform.std.core.bytes.Bytes)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_ActorGrouping_.Join -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_ActorGrouping_.Leave -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_ActorGrouping_.Members -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_ActorGrouping_.Subscribe -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_ActorGrouping_.Joined -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_Node_) })(payload)
            is __Cont_ActorGrouping_.Left -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })(payload)
            is __Cont_ActorGrouping_.Control -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BytesCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_ActorGroup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_ActorGroup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                __PROTO_NodeGroupWatcher_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_NodeGroupWatcher__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

fun mirror(group: Int, members: List<Int>) {
    salvo.std.net.viewSet(group, members)
}

fun admit(list: salvo.platform.std.core.list.MutList<Int>, a: Int): Boolean {
    for (x in salvo.platform.std.core.list.each(list)) {
        if (salvo.std.core.actor.eq(x, a)) {
            return false
        }
    }
    salvo.std.core.list.addPlatform_(list, a)
    return true
}

fun containsNode(list: List<NodeId>, n: NodeId): Boolean {
    for (x in salvo.platform.std.core.list.each(list)) {
        if (salvo.std.net.eq__NodeId_NodeId_(x, n)) {
            return true
        }
    }
    return false
}

fun withdraw(list: salvo.platform.std.core.list.MutList<Int>, a: Int): Boolean {
    var mutIndex: Int? = null
    var i: Int = 0
    for (x in salvo.platform.std.core.list.each(list)) {
        if (salvo.std.core.actor.eq(x, a)) {
            mutIndex = i
        }
        i = (i + 1)
    }
    if ((mutIndex == null)) {
        return false
    }
    val mutIndex__1_: Int = mutIndex!!
    val _removed: Int? = salvo.std.core.list.removeAtPlatform_(list, mutIndex__1_)
    return true
}

fun nodeOf(a: Int): NodeId {
    return NodeId(value = kotlin.run {
        val __proj__1_: salvo.std.runtime.routing.RemoteRef = salvo.std.runtime.routing.identity((a))
        __proj__1_.node
    })
}

fun viewSet(group: Int, members: List<Int>) {
    val ixs: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    for (m in salvo.platform.std.core.list.each(members)) {
        salvo.std.core.list.addPlatform_(ixs, (m))
    }
    salvo.std.runtime.routing.viewSet((group), ixs)
}

fun viewMembers(group: Int): List<Int> {
    val out: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    for (ix in salvo.platform.std.core.list.each(salvo.std.runtime.routing.viewMembers((group)))) {
        salvo.std.core.list.addPlatform_(out, (ix))
    }
    return out
}

fun viewVersion(group: Int): Long {
    return salvo.std.runtime.routing.viewVersion((group))
}

fun viewRefresh(group: Int) {
    salvo.std.runtime.routing.viewRefresh((group))
}

fun viewWait(group: Int, seen: Long, nanos: Long) {
    salvo.std.runtime.routing.viewWait((group), seen, nanos)
}

data class RouteMember(
    val addr: Int,
    val local: Boolean,
)

object __Codec_RouteMember_ : salvo.WireCodec<RouteMember> {
    override fun enc(v: RouteMember, out: salvo.WireOut) {
        salvo.EffCodec.enc(v.addr, out)
        salvo.BoolCodec.enc(v.local, out)
    }
    override fun dec(inp: salvo.WireIn): RouteMember = RouteMember(salvo.EffCodec.dec(inp), salvo.BoolCodec.dec(inp))
}

data class RouteView(
    val members: List<RouteMember>,
    val version: Long,
)

object __Codec_RouteView_ : salvo.WireCodec<RouteView> {
    override fun enc(v: RouteView, out: salvo.WireOut) {
        salvo.ListCodec(__Codec_RouteMember_).enc(v.members, out)
        salvo.LongCodec.enc(v.version, out)
    }
    override fun dec(inp: salvo.WireIn): RouteView = RouteView(salvo.ListCodec(__Codec_RouteMember_).dec(inp), salvo.LongCodec.dec(inp))
}

fun routeView(group: Int): RouteView {
    val version: Long = salvo.std.net.viewVersion(group)
    val members: salvo.platform.std.core.list.MutList<RouteMember> = mutableListOf<RouteMember>()
    for (m in salvo.platform.std.core.list.each(salvo.std.net.viewMembers(group))) {
        salvo.std.core.list.addPlatform_(members, RouteMember(addr = m, local = salvo.std.net.eq__NodeId_NodeId_(salvo.std.net.nodeOf(m), salvo.std.net.thisNode())))
    }
    return RouteView(members = members.toMutableList(), version = version)
}

fun routeWait(group: Int, view: RouteView, wait: salvo.std.time.Duration, config: RouteConfig): salvo.std.time.Duration {
    salvo.std.net.viewWait(group, view.version, wait.nanos)
    val next: Long = (wait.nanos * 2L)
    if ((next > config.maxWait.nanos)) {
        return config.maxWait
    }
    return salvo.std.time.Duration(nanos = next)
}

fun defaultRouteConfig(): RouteConfig {
    return RouteConfig(firstWait = salvo.std.time.Duration(nanos = 1000000L), maxWait = salvo.std.time.Duration(nanos = 5000000000L))
}

data class RouteConfig(
    val firstWait: salvo.std.time.Duration = salvo.std.time.Duration(nanos = 1000000L),
    val maxWait: salvo.std.time.Duration = salvo.std.time.Duration(nanos = 5000000000L),
)

object __Codec_RouteConfig_ : salvo.WireCodec<RouteConfig> {
    override fun enc(v: RouteConfig, out: salvo.WireOut) {
        salvo.std.time.__Codec_Duration_.enc(v.firstWait, out)
        salvo.std.time.__Codec_Duration_.enc(v.maxWait, out)
    }
    override fun dec(inp: salvo.WireIn): RouteConfig = RouteConfig(salvo.std.time.__Codec_Duration_.dec(inp), salvo.std.time.__Codec_Duration_.dec(inp))
}

fun leastLoaded(view: RouteView, preferLocal: Boolean): Int? {
    var best: RouteMember? = null
    var bestPending: Int = 0
    for (a in salvo.platform.std.core.list.each(view.members)) {
        val load: Int = salvo.std.net.pending(a.addr)
        if ((best == null)) {
            best = a
            bestPending = load
        } else {
            val best__1_: RouteMember = best!!
            val b: RouteMember = best__1_
            val take: Boolean = (if (((preferLocal && a.local) && !(b.local))) {
                true
            } else if (((preferLocal && !(a.local)) && b.local)) {
                false
            } else {
                (load < bestPending)
            })
            if (take) {
                best = a
                bestPending = load
            }
        }
    }
    val chosen: RouteMember = when {
        (best != null) -> {
            val best__2_: RouteMember = best!!
            best__2_
        }
        else -> {
            return null
        }
    }
    return chosen.addr
}

interface Leader {
    fun leader(): NodeId?
}

class __Mon_Leader_(
    private val inner: Leader,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Leader {
    override fun leader(): NodeId? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.leader() } finally { lock.unlock() }
    }
}

class StaticLeader(private val node: NodeId) : Leader {
    override fun leader(): NodeId? {
        return node
    }
}

fun onLeader(leader_: Leader, view: RouteView): Int? {
    val l: NodeId = kotlin.run {
        val __pick3_: NodeId? = leader_.leader()
        when {
            (__pick3_ != null) -> {
                val __pick3__1_: NodeId = __pick3_!!
                __pick3__1_
            }
            else -> {
                return null
            }
        }
    }
    for (a in salvo.platform.std.core.list.each(view.members)) {
        if (salvo.std.net.eq__NodeId_NodeId_(salvo.std.net.nodeOf(a.addr), l)) {
            return a.addr
        }
    }
    return null
}


class __Platform_HostTcpTransport_(bind: NodeEndpoint) : __Platform_Transport_(salvo.platform.std.net.HostTcpTransport(bind))

interface MemNet {
    fun attach(at: NodeEndpoint, sink: Int)
    fun detach(at: NodeEndpoint)
    fun route(from: NodeEndpoint, to: NodeEndpoint, out: salvo.SalvoReply)
    fun partition(a: NodeEndpoint, b: NodeEndpoint)
    fun heal(a: NodeEndpoint, b: NodeEndpoint)
    fun kill(node: NodeEndpoint)
    fun delivered(out: salvo.SalvoReply)
    data class Attach(
        val at: NodeEndpoint,
        val sink: Int,
    )
    data class Detach(
        val at: NodeEndpoint,
    )
    data class Route(
        val from: NodeEndpoint,
        val to: NodeEndpoint,
        val out: salvo.SalvoReply,
    )
    data class Partition(
        val a: NodeEndpoint,
        val b: NodeEndpoint,
    )
    data class Heal(
        val a: NodeEndpoint,
        val b: NodeEndpoint,
    )
    data class Kill(
        val node: NodeEndpoint,
    )
    data class Delivered(
        val out: salvo.SalvoReply,
    )
}

object __Codec_MemNet_Attach_ : salvo.WireCodec<MemNet.Attach> {
    override fun enc(v: MemNet.Attach, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.at, out)
        salvo.EffCodec.enc(v.sink, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Attach = MemNet.Attach(__Codec_NodeEndpoint_.dec(inp), salvo.EffCodec.dec(inp))
}

object __Codec_MemNet_Detach_ : salvo.WireCodec<MemNet.Detach> {
    override fun enc(v: MemNet.Detach, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Detach = MemNet.Detach(__Codec_NodeEndpoint_.dec(inp))
}

object __Codec_MemNet_Route_ : salvo.WireCodec<MemNet.Route> {
    override fun enc(v: MemNet.Route, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.from, out)
        __Codec_NodeEndpoint_.enc(v.to, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Route = MemNet.Route(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp), salvo.ReplyCodec.dec(inp))
}

object __Codec_MemNet_Partition_ : salvo.WireCodec<MemNet.Partition> {
    override fun enc(v: MemNet.Partition, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.a, out)
        __Codec_NodeEndpoint_.enc(v.b, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Partition = MemNet.Partition(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
}

object __Codec_MemNet_Heal_ : salvo.WireCodec<MemNet.Heal> {
    override fun enc(v: MemNet.Heal, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.a, out)
        __Codec_NodeEndpoint_.enc(v.b, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Heal = MemNet.Heal(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
}

object __Codec_MemNet_Kill_ : salvo.WireCodec<MemNet.Kill> {
    override fun enc(v: MemNet.Kill, out: salvo.WireOut) {
        __Codec_NodeEndpoint_.enc(v.node, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Kill = MemNet.Kill(__Codec_NodeEndpoint_.dec(inp))
}

object __Codec_MemNet_Delivered_ : salvo.WireCodec<MemNet.Delivered> {
    override fun enc(v: MemNet.Delivered, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): MemNet.Delivered = MemNet.Delivered(salvo.ReplyCodec.dec(inp))
}

class __Mon_MemNet_(
    private val inner: MemNet,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : MemNet {
    override fun attach(at: NodeEndpoint, sink: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.attach(at, sink) } finally { lock.unlock() }
    }
    override fun detach(at: NodeEndpoint) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.detach(at) } finally { lock.unlock() }
    }
    override fun route(from: NodeEndpoint, to: NodeEndpoint, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.route(from, to, out) } finally { lock.unlock() }
    }
    override fun partition(a: NodeEndpoint, b: NodeEndpoint) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.partition(a, b) } finally { lock.unlock() }
    }
    override fun heal(a: NodeEndpoint, b: NodeEndpoint) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.heal(a, b) } finally { lock.unlock() }
    }
    override fun kill(node: NodeEndpoint) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.kill(node) } finally { lock.unlock() }
    }
    override fun delivered(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.delivered(out) } finally { lock.unlock() }
    }
}

class MemNetwork : MemNet {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_MemNetwork_> = kotlin.collections.mutableMapOf()
    var listeners: salvo.platform.std.core.map.MutMap<NodeEndpoint, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<NodeEndpoint, Int>>(), { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
    var cuts: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var dead: salvo.platform.std.core.set.MutSet<NodeEndpoint> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<NodeEndpoint>(), { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
    var count: Int = 0
    override fun attach(at: NodeEndpoint, sink: Int) {
        salvo.std.core.set.removePlatform_(dead, at, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
        salvo.std.core.map.putPlatform_(listeners, at, sink, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
    }
    override fun detach(at: NodeEndpoint) {
        salvo.std.core.map.removePlatform_(listeners, at, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
    }
    override fun route(from: NodeEndpoint, to: NodeEndpoint, out: salvo.SalvoReply) {
        if ((salvo.std.core.set.containsPlatform_(dead, to, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) }) || salvo.std.core.set.containsPlatform_(cuts, salvo.std.net.cutKey(from, to), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.SalvoSched.replyWire(out, null, salvo.OptCodec(salvo.EffCodec))
            return
        }
        val sink: Int? = salvo.std.core.map.getPlatform_(listeners, to, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
        if ((sink == null)) {
            salvo.SalvoSched.replyWire(out, null, salvo.OptCodec(salvo.EffCodec))
            return
        }
        count = (count + 1)
        val sink__1_: Int = sink!!
        salvo.SalvoSched.replyWire(out, sink__1_, salvo.OptCodec(salvo.EffCodec))
    }
    override fun partition(a: NodeEndpoint, b: NodeEndpoint) {
        salvo.std.core.set.addPlatform_(cuts, salvo.std.net.cutKey(a, b), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.set.addPlatform_(cuts, salvo.std.net.cutKey(b, a), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun heal(a: NodeEndpoint, b: NodeEndpoint) {
        salvo.std.core.set.removePlatform_(cuts, salvo.std.net.cutKey(a, b), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.set.removePlatform_(cuts, salvo.std.net.cutKey(b, a), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    }
    override fun kill(node: NodeEndpoint) {
        salvo.std.core.map.removePlatform_(listeners, node, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
        salvo.std.core.set.addPlatform_(dead, node, { __a0_ -> salvo.std.net.hash__NodeEndpoint_(__a0_) }, { __a0_, __a1_ -> salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_) })
    }
    override fun delivered(out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, count, salvo.IntCodec)
    }
}

class __Actor_MemNetwork_(private val handler: MemNetwork) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.std.net.__dispatch_MemNetwork_MemNet_(handler, msg as __Msg_MemNet_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_MemNetwork_.Attach -> handler.attach(c.at, value as Int)
            is __Cont_MemNetwork_.Detach -> handler.detach(value as NodeEndpoint)
            is __Cont_MemNetwork_.Route -> handler.route(c.from, c.to, value as salvo.SalvoReply)
            is __Cont_MemNetwork_.Partition -> handler.partition(c.a, value as NodeEndpoint)
            is __Cont_MemNetwork_.Heal -> handler.heal(c.a, value as NodeEndpoint)
            is __Cont_MemNetwork_.Kill -> handler.kill(value as NodeEndpoint)
            is __Cont_MemNetwork_.Delivered -> handler.delivered(value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_MemNetwork_.Attach -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })(payload)
            is __Cont_MemNetwork_.Detach -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_NodeEndpoint_) })(payload)
            is __Cont_MemNetwork_.Route -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_MemNetwork_.Partition -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_NodeEndpoint_) })(payload)
            is __Cont_MemNetwork_.Heal -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_NodeEndpoint_) })(payload)
            is __Cont_MemNetwork_.Kill -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_NodeEndpoint_) })(payload)
            is __Cont_MemNetwork_.Delivered -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_MemNet_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_MemNet__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class MemTransport(private val me: NodeEndpoint, private val net: Int) : Transport {
    override fun listen(at: NodeEndpoint, sink: Int): salvo.std.core.result.Result<Unit, NetError> {
        salvo.SalvoSched.sendWire(net, __Msg_MemNet_.Attach(at, sink), __PROTO_MemNet_, __Codec___Msg_MemNet__)
        return salvo.std.core.result.Result.Ok<Unit, NetError>(Unit)
    }
    override fun unlisten(at: NodeEndpoint) {
        salvo.SalvoSched.sendWire(net, __Msg_MemNet_.Detach(at), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun deliver(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Unit, NetError> {
        val sink: Int? = kotlin.run {
            val (out, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.OptCodec(salvo.EffCodec)) })
            salvo.SalvoSched.sendWire(net, __Msg_MemNet_.Route(me, to, out), __PROTO_MemNet_, __Codec___Msg_MemNet__)
            salvo.SalvoSched.awaitReply(__wid_) as Int?
        }
        if ((sink == null)) {
            return salvo.std.core.result.Result.Err<Unit, NetError>(NetError.Unreachable(Unreachable(to = to)))
        }
        val sink__1_: Int = sink!!
        salvo.SalvoSched.sendWire(sink__1_, __Msg_Inbound_.ReceiveFrame(me, frame), __PROTO_Inbound_, __Codec___Msg_Inbound__)
        return salvo.std.core.result.Result.Ok<Unit, NetError>(Unit)
    }
    override fun localEndpoint(): NodeEndpoint {
        return me
    }
}

fun cutKey(a: NodeEndpoint, b: NodeEndpoint): String {
    return "${salvo.std.net.toStr__NodeEndpoint_(a)}>${salvo.std.net.toStr__NodeEndpoint_(b)}"
}


sealed interface HandshakeReply {
    val value: Any?
    data class PeerHello(override val value: salvo.std.net.PeerHello) : HandshakeReply
    data class PeerGone(override val value: salvo.std.net.PeerGone) : HandshakeReply
    data class PeerIntro(override val value: salvo.std.net.PeerIntro) : HandshakeReply
}

fun cmp(a: NodeEndpoint, b: NodeEndpoint): Int {
    val c: Int = salvo.__salvoCompare_(a.host, b.host)
    if ((c != 0)) {
        return c
    }
    val c__1_: Int = (a.port).compareTo(b.port)
    if ((c__1_ != 0)) {
        return c__1_
    }
    return 0
}

fun hash__NodeEndpoint_(value: NodeEndpoint): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.host).hashCode().toLong())
    h = salvo.std.core.compare.mixHash(h, (value.port).hashCode().toLong())
    return h
}

fun eq__NodeEndpoint_NodeEndpoint_(a: NodeEndpoint, b: NodeEndpoint): Boolean {
    if (!(((a.host) == (b.host)))) {
        return false
    }
    if (!(((a.port) == (b.port)))) {
        return false
    }
    return true
}

fun hash__NodeId_(value: NodeId): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.value).hashCode().toLong())
    return h
}

fun eq__NodeId_NodeId_(a: NodeId, b: NodeId): Boolean {
    if (!(((a.value) == (b.value)))) {
        return false
    }
    return true
}

fun hash__Node_(value: Node): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, salvo.std.net.hash__NodeId_(value.id))
    h = salvo.std.core.compare.mixHash(h, salvo.std.net.hash__NodeEndpoint_(value.at))
    return h
}

fun eq__Node_Node_(a: Node, b: Node): Boolean {
    if (!(salvo.std.net.eq__NodeId_NodeId_(a.id, b.id))) {
        return false
    }
    if (!(salvo.std.net.eq__NodeEndpoint_NodeEndpoint_(a.at, b.at))) {
        return false
    }
    return true
}


sealed class __Msg_Inbound_ {
    class ReceiveFrame(val from: NodeEndpoint, val frame: salvo.platform.std.core.bytes.Bytes) : __Msg_Inbound_()
}

object __Codec___Msg_Inbound__ : salvo.WireCodec<__Msg_Inbound_> {
    override fun enc(v: __Msg_Inbound_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Inbound_.ReceiveFrame -> { salvo.StrCodec.enc("receive_frame", out); __Codec_NodeEndpoint_.enc(v.from, out); salvo.BytesCodec.enc(v.frame, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Inbound_ = when (salvo.StrCodec.dec(inp)) {
            "receive_frame" -> __Msg_Inbound_.ReceiveFrame(__Codec_NodeEndpoint_.dec(inp), salvo.BytesCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Inbound_: String = "8e46ddb2a3e90b03"


sealed class __Msg_Outbound_ {
    class SendFrame(val to: NodeEndpoint, val frame: salvo.platform.std.core.bytes.Bytes) : __Msg_Outbound_()
}

object __Codec___Msg_Outbound__ : salvo.WireCodec<__Msg_Outbound_> {
    override fun enc(v: __Msg_Outbound_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Outbound_.SendFrame -> { salvo.StrCodec.enc("send_frame", out); __Codec_NodeEndpoint_.enc(v.to, out); salvo.BytesCodec.enc(v.frame, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Outbound_ = when (salvo.StrCodec.dec(inp)) {
            "send_frame" -> __Msg_Outbound_.SendFrame(__Codec_NodeEndpoint_.dec(inp), salvo.BytesCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Outbound_: String = "e754249e848e9986"


sealed class __Msg_NodeGroup_ {
    class Members(val out: salvo.SalvoReply) : __Msg_NodeGroup_()
    class Subscribe(val w: Int) : __Msg_NodeGroup_()
    class Leave() : __Msg_NodeGroup_()
}

object __Codec___Msg_NodeGroup__ : salvo.WireCodec<__Msg_NodeGroup_> {
    override fun enc(v: __Msg_NodeGroup_, out: salvo.WireOut) {
        when (v) {
            is __Msg_NodeGroup_.Members -> { salvo.StrCodec.enc("members", out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_NodeGroup_.Subscribe -> { salvo.StrCodec.enc("subscribe", out); salvo.EffCodec.enc(v.w, out) }
            is __Msg_NodeGroup_.Leave -> { salvo.StrCodec.enc("leave", out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_NodeGroup_ = when (salvo.StrCodec.dec(inp)) {
            "members" -> __Msg_NodeGroup_.Members(salvo.ReplyCodec.dec(inp))
            "subscribe" -> __Msg_NodeGroup_.Subscribe(salvo.EffCodec.dec(inp))
            "leave" -> __Msg_NodeGroup_.Leave()
        else -> throw salvo.WireError()
    }
}

const val __PROTO_NodeGroup_: String = "c0b5f9f569a14151"


sealed class __Msg_NodeGroupWatcher_ {
    class Joined(val n: Node) : __Msg_NodeGroupWatcher_()
    class Left(val n: Node, val why: String) : __Msg_NodeGroupWatcher_()
}

object __Codec___Msg_NodeGroupWatcher__ : salvo.WireCodec<__Msg_NodeGroupWatcher_> {
    override fun enc(v: __Msg_NodeGroupWatcher_, out: salvo.WireOut) {
        when (v) {
            is __Msg_NodeGroupWatcher_.Joined -> { salvo.StrCodec.enc("joined", out); __Codec_Node_.enc(v.n, out) }
            is __Msg_NodeGroupWatcher_.Left -> { salvo.StrCodec.enc("left", out); __Codec_Node_.enc(v.n, out); salvo.StrCodec.enc(v.why, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_NodeGroupWatcher_ = when (salvo.StrCodec.dec(inp)) {
            "joined" -> __Msg_NodeGroupWatcher_.Joined(__Codec_Node_.dec(inp))
            "left" -> __Msg_NodeGroupWatcher_.Left(__Codec_Node_.dec(inp), salvo.StrCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_NodeGroupWatcher_: String = "db3e0aa5831c2e44"


sealed class __Msg_ActorGroup_ {
    class Join(val member: Int) : __Msg_ActorGroup_()
    class Leave(val member: Int) : __Msg_ActorGroup_()
    class Members(val out: salvo.SalvoReply) : __Msg_ActorGroup_()
    class Subscribe(val w: Int) : __Msg_ActorGroup_()
    class Refresh() : __Msg_ActorGroup_()
}

object __Codec___Msg_ActorGroup__ : salvo.WireCodec<__Msg_ActorGroup_> {
    override fun enc(v: __Msg_ActorGroup_, out: salvo.WireOut) {
        when (v) {
            is __Msg_ActorGroup_.Join -> { salvo.StrCodec.enc("join", out); salvo.EffCodec.enc(v.member, out) }
            is __Msg_ActorGroup_.Leave -> { salvo.StrCodec.enc("leave", out); salvo.EffCodec.enc(v.member, out) }
            is __Msg_ActorGroup_.Members -> { salvo.StrCodec.enc("members", out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_ActorGroup_.Subscribe -> { salvo.StrCodec.enc("subscribe", out); salvo.EffCodec.enc(v.w, out) }
            is __Msg_ActorGroup_.Refresh -> { salvo.StrCodec.enc("refresh", out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_ActorGroup_ = when (salvo.StrCodec.dec(inp)) {
            "join" -> __Msg_ActorGroup_.Join(salvo.EffCodec.dec(inp))
            "leave" -> __Msg_ActorGroup_.Leave(salvo.EffCodec.dec(inp))
            "members" -> __Msg_ActorGroup_.Members(salvo.ReplyCodec.dec(inp))
            "subscribe" -> __Msg_ActorGroup_.Subscribe(salvo.EffCodec.dec(inp))
            "refresh" -> __Msg_ActorGroup_.Refresh()
        else -> throw salvo.WireError()
    }
}

const val __PROTO_ActorGroup_: String = "ec55c793b6e98de6"


sealed class __Msg_ActorGroupWatcher_ {
    class Joined(val member: Int) : __Msg_ActorGroupWatcher_()
    class Left(val member: Int) : __Msg_ActorGroupWatcher_()
}

object __Codec___Msg_ActorGroupWatcher__ : salvo.WireCodec<__Msg_ActorGroupWatcher_> {
    override fun enc(v: __Msg_ActorGroupWatcher_, out: salvo.WireOut) {
        when (v) {
            is __Msg_ActorGroupWatcher_.Joined -> { salvo.StrCodec.enc("joined", out); salvo.EffCodec.enc(v.member, out) }
            is __Msg_ActorGroupWatcher_.Left -> { salvo.StrCodec.enc("left", out); salvo.EffCodec.enc(v.member, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_ActorGroupWatcher_ = when (salvo.StrCodec.dec(inp)) {
            "joined" -> __Msg_ActorGroupWatcher_.Joined(salvo.EffCodec.dec(inp))
            "left" -> __Msg_ActorGroupWatcher_.Left(salvo.EffCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_ActorGroupWatcher_: String = "286f4bc93c017b27"


sealed class __Msg_MemNet_ {
    class Attach(val at: NodeEndpoint, val sink: Int) : __Msg_MemNet_()
    class Detach(val at: NodeEndpoint) : __Msg_MemNet_()
    class Route(val from: NodeEndpoint, val to: NodeEndpoint, val out: salvo.SalvoReply) : __Msg_MemNet_()
    class Partition(val a: NodeEndpoint, val b: NodeEndpoint) : __Msg_MemNet_()
    class Heal(val a: NodeEndpoint, val b: NodeEndpoint) : __Msg_MemNet_()
    class Kill(val node: NodeEndpoint) : __Msg_MemNet_()
    class Delivered(val out: salvo.SalvoReply) : __Msg_MemNet_()
}

object __Codec___Msg_MemNet__ : salvo.WireCodec<__Msg_MemNet_> {
    override fun enc(v: __Msg_MemNet_, out: salvo.WireOut) {
        when (v) {
            is __Msg_MemNet_.Attach -> { salvo.StrCodec.enc("attach", out); __Codec_NodeEndpoint_.enc(v.at, out); salvo.EffCodec.enc(v.sink, out) }
            is __Msg_MemNet_.Detach -> { salvo.StrCodec.enc("detach", out); __Codec_NodeEndpoint_.enc(v.at, out) }
            is __Msg_MemNet_.Route -> { salvo.StrCodec.enc("route", out); __Codec_NodeEndpoint_.enc(v.from, out); __Codec_NodeEndpoint_.enc(v.to, out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_MemNet_.Partition -> { salvo.StrCodec.enc("partition", out); __Codec_NodeEndpoint_.enc(v.a, out); __Codec_NodeEndpoint_.enc(v.b, out) }
            is __Msg_MemNet_.Heal -> { salvo.StrCodec.enc("heal", out); __Codec_NodeEndpoint_.enc(v.a, out); __Codec_NodeEndpoint_.enc(v.b, out) }
            is __Msg_MemNet_.Kill -> { salvo.StrCodec.enc("kill", out); __Codec_NodeEndpoint_.enc(v.node, out) }
            is __Msg_MemNet_.Delivered -> { salvo.StrCodec.enc("delivered", out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_MemNet_ = when (salvo.StrCodec.dec(inp)) {
            "attach" -> __Msg_MemNet_.Attach(__Codec_NodeEndpoint_.dec(inp), salvo.EffCodec.dec(inp))
            "detach" -> __Msg_MemNet_.Detach(__Codec_NodeEndpoint_.dec(inp))
            "route" -> __Msg_MemNet_.Route(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp), salvo.ReplyCodec.dec(inp))
            "partition" -> __Msg_MemNet_.Partition(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
            "heal" -> __Msg_MemNet_.Heal(__Codec_NodeEndpoint_.dec(inp), __Codec_NodeEndpoint_.dec(inp))
            "kill" -> __Msg_MemNet_.Kill(__Codec_NodeEndpoint_.dec(inp))
            "delivered" -> __Msg_MemNet_.Delivered(salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_MemNet_: String = "1fb525e596c94ad4"


sealed class __Cont_Sending_ {
    class SendFrame(val to: NodeEndpoint) : __Cont_Sending_()
}


sealed class __Cont_Receiving_ {
    class ReceiveFrame(val from: NodeEndpoint) : __Cont_Receiving_()
}


sealed class __Cont_StaticNodeGroup_ {
    class Members() : __Cont_StaticNodeGroup_()
    class Subscribe() : __Cont_StaticNodeGroup_()
    class Control(val from: NodeId) : __Cont_StaticNodeGroup_()
}


sealed class __Priv_StaticNodeGroup_ {
    object Init : __Priv_StaticNodeGroup_()
    class Control(val from: NodeId, val data: salvo.platform.std.core.bytes.Bytes) : __Priv_StaticNodeGroup_()
}


sealed class __Cont_GossipNodeGroup_ {
    class Members() : __Cont_GossipNodeGroup_()
    class Subscribe() : __Cont_GossipNodeGroup_()
    class Control(val from: NodeId) : __Cont_GossipNodeGroup_()
}


sealed class __Priv_GossipNodeGroup_ {
    object Init : __Priv_GossipNodeGroup_()
    class Control(val from: NodeId, val data: salvo.platform.std.core.bytes.Bytes) : __Priv_GossipNodeGroup_()
}


sealed class __Cont_ActorGrouping_ {
    class Join() : __Cont_ActorGrouping_()
    class Leave() : __Cont_ActorGrouping_()
    class Members() : __Cont_ActorGrouping_()
    class Subscribe() : __Cont_ActorGrouping_()
    class Joined() : __Cont_ActorGrouping_()
    class Left(val n: Node) : __Cont_ActorGrouping_()
    class Control(val from: NodeId) : __Cont_ActorGrouping_()
}


sealed class __Priv_ActorGrouping_ {
    object Init : __Priv_ActorGrouping_()
    class Control(val from: NodeId, val data: salvo.platform.std.core.bytes.Bytes) : __Priv_ActorGrouping_()
}


sealed class __Cont_MemNetwork_ {
    class Attach(val at: NodeEndpoint) : __Cont_MemNetwork_()
    class Detach() : __Cont_MemNetwork_()
    class Route(val from: NodeEndpoint, val to: NodeEndpoint) : __Cont_MemNetwork_()
    class Partition(val a: NodeEndpoint) : __Cont_MemNetwork_()
    class Heal(val a: NodeEndpoint) : __Cont_MemNetwork_()
    class Kill() : __Cont_MemNetwork_()
    class Delivered() : __Cont_MemNetwork_()
}

class __Stub_Inbound_(private val addr_: Int) : Inbound {
    override fun receiveFrame(from: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Inbound_.ReceiveFrame(from, frame), __PROTO_Inbound_, __Codec___Msg_Inbound__)
    }
}

class __Stub_Outbound_(private val addr_: Int) : Outbound {
    override fun sendFrame(to: NodeEndpoint, frame: salvo.platform.std.core.bytes.Bytes) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Outbound_.SendFrame(to, frame), __PROTO_Outbound_, __Codec___Msg_Outbound__)
    }
}

class __Stub_NodeGroup_(private val addr_: Int) : NodeGroup {
    override fun members(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_NodeGroup_.Members(out), __PROTO_NodeGroup_, __Codec___Msg_NodeGroup__)
    }
    override fun subscribe(w: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_NodeGroup_.Subscribe(w), __PROTO_NodeGroup_, __Codec___Msg_NodeGroup__)
    }
    override fun leave() {
        salvo.SalvoSched.sendWire(addr_, __Msg_NodeGroup_.Leave(), __PROTO_NodeGroup_, __Codec___Msg_NodeGroup__)
    }
}

class __Stub_NodeGroupWatcher_(private val addr_: Int) : NodeGroupWatcher {
    override fun joined(n: Node) {
        salvo.SalvoSched.sendWire(addr_, __Msg_NodeGroupWatcher_.Joined(n), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
    }
    override fun left(n: Node, why: String) {
        salvo.SalvoSched.sendWire(addr_, __Msg_NodeGroupWatcher_.Left(n, why), __PROTO_NodeGroupWatcher_, __Codec___Msg_NodeGroupWatcher__)
    }
}

class __Stub_ActorGroup_(private val addr_: Int) : ActorGroup {
    override fun join(member: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroup_.Join(member), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
    }
    override fun leave(member: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroup_.Leave(member), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
    }
    override fun members(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroup_.Members(out), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
    }
    override fun subscribe(w: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroup_.Subscribe(w), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
    }
    override fun refresh() {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroup_.Refresh(), __PROTO_ActorGroup_, __Codec___Msg_ActorGroup__)
    }
}

class __Stub_ActorGroupWatcher_(private val addr_: Int) : ActorGroupWatcher {
    override fun joined(member: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroupWatcher_.Joined(member), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
    }
    override fun left(member: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_ActorGroupWatcher_.Left(member), __PROTO_ActorGroupWatcher_, __Codec___Msg_ActorGroupWatcher__)
    }
}

class __Stub_MemNet_(private val addr_: Int) : MemNet {
    override fun attach(at: NodeEndpoint, sink: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Attach(at, sink), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun detach(at: NodeEndpoint) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Detach(at), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun route(from: NodeEndpoint, to: NodeEndpoint, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Route(from, to, out), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun partition(a: NodeEndpoint, b: NodeEndpoint) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Partition(a, b), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun heal(a: NodeEndpoint, b: NodeEndpoint) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Heal(a, b), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun kill(node: NodeEndpoint) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Kill(node), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
    override fun delivered(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_MemNet_.Delivered(out), __PROTO_MemNet_, __Codec___Msg_MemNet__)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Sending_Outbound_(__handler_: Sending, __msg_: __Msg_Outbound_) {
    when {
        (__msg_ is __Msg_Outbound_.SendFrame) -> {
            val to = (__msg_ as __Msg_Outbound_.SendFrame).to
            val frame = (__msg_ as __Msg_Outbound_.SendFrame).frame
            __handler_.sendFrame(to, frame)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Receiving_Inbound_(__handler_: Receiving, __msg_: __Msg_Inbound_) {
    when {
        (__msg_ is __Msg_Inbound_.ReceiveFrame) -> {
            val from = (__msg_ as __Msg_Inbound_.ReceiveFrame).from
            val frame = (__msg_ as __Msg_Inbound_.ReceiveFrame).frame
            __handler_.receiveFrame(from, frame)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_StaticNodeGroup_NodeGroup_(__handler_: StaticNodeGroup, __msg_: __Msg_NodeGroup_) {
    when {
        (__msg_ is __Msg_NodeGroup_.Members) -> {
            val out = (__msg_ as __Msg_NodeGroup_.Members).out
            __handler_.members(out)
        }
        (__msg_ is __Msg_NodeGroup_.Subscribe) -> {
            val w = (__msg_ as __Msg_NodeGroup_.Subscribe).w
            __handler_.subscribe(w)
        }
        (__msg_ is __Msg_NodeGroup_.Leave) -> {
            __handler_.leave()
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_StaticNodeGroup_(__handler_: StaticNodeGroup, __msg_: __Priv_StaticNodeGroup_) {
    when {
        (__msg_ is __Priv_StaticNodeGroup_.Init) -> {
            __handler_.init()
        }
        (__msg_ is __Priv_StaticNodeGroup_.Control) -> {
            val from = (__msg_ as __Priv_StaticNodeGroup_.Control).from
            val data = (__msg_ as __Priv_StaticNodeGroup_.Control).data
            __handler_.control(from, data)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_GossipNodeGroup_NodeGroup_(__handler_: GossipNodeGroup, __msg_: __Msg_NodeGroup_) {
    when {
        (__msg_ is __Msg_NodeGroup_.Members) -> {
            val out = (__msg_ as __Msg_NodeGroup_.Members).out
            __handler_.members(out)
        }
        (__msg_ is __Msg_NodeGroup_.Subscribe) -> {
            val w = (__msg_ as __Msg_NodeGroup_.Subscribe).w
            __handler_.subscribe(w)
        }
        (__msg_ is __Msg_NodeGroup_.Leave) -> {
            __handler_.leave()
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_GossipNodeGroup_(__handler_: GossipNodeGroup, __msg_: __Priv_GossipNodeGroup_) {
    when {
        (__msg_ is __Priv_GossipNodeGroup_.Init) -> {
            __handler_.init()
        }
        (__msg_ is __Priv_GossipNodeGroup_.Control) -> {
            val from = (__msg_ as __Priv_GossipNodeGroup_.Control).from
            val data = (__msg_ as __Priv_GossipNodeGroup_.Control).data
            __handler_.control(from, data)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_ActorGrouping_ActorGroup_(__handler_: ActorGrouping, __msg_: __Msg_ActorGroup_) {
    when {
        (__msg_ is __Msg_ActorGroup_.Join) -> {
            val member = (__msg_ as __Msg_ActorGroup_.Join).member
            __handler_.join(member)
        }
        (__msg_ is __Msg_ActorGroup_.Leave) -> {
            val member = (__msg_ as __Msg_ActorGroup_.Leave).member
            __handler_.leave(member)
        }
        (__msg_ is __Msg_ActorGroup_.Members) -> {
            val out = (__msg_ as __Msg_ActorGroup_.Members).out
            __handler_.members(out)
        }
        (__msg_ is __Msg_ActorGroup_.Subscribe) -> {
            val w = (__msg_ as __Msg_ActorGroup_.Subscribe).w
            __handler_.subscribe(w)
        }
        (__msg_ is __Msg_ActorGroup_.Refresh) -> {
            __handler_.refresh()
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_ActorGrouping_NodeGroupWatcher_(__handler_: ActorGrouping, __msg_: __Msg_NodeGroupWatcher_) {
    when {
        (__msg_ is __Msg_NodeGroupWatcher_.Joined) -> {
            val n = (__msg_ as __Msg_NodeGroupWatcher_.Joined).n
            __handler_.joined(n)
        }
        (__msg_ is __Msg_NodeGroupWatcher_.Left) -> {
            val n = (__msg_ as __Msg_NodeGroupWatcher_.Left).n
            val why = (__msg_ as __Msg_NodeGroupWatcher_.Left).why
            __handler_.left(n, why)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_ActorGrouping_(__handler_: ActorGrouping, __msg_: __Priv_ActorGrouping_) {
    when {
        (__msg_ is __Priv_ActorGrouping_.Init) -> {
            __handler_.init()
        }
        (__msg_ is __Priv_ActorGrouping_.Control) -> {
            val from = (__msg_ as __Priv_ActorGrouping_.Control).from
            val data = (__msg_ as __Priv_ActorGrouping_.Control).data
            __handler_.control(from, data)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_MemNetwork_MemNet_(__handler_: MemNetwork, __msg_: __Msg_MemNet_) {
    when {
        (__msg_ is __Msg_MemNet_.Attach) -> {
            val at = (__msg_ as __Msg_MemNet_.Attach).at
            val sink = (__msg_ as __Msg_MemNet_.Attach).sink
            __handler_.attach(at, sink)
        }
        (__msg_ is __Msg_MemNet_.Detach) -> {
            val at = (__msg_ as __Msg_MemNet_.Detach).at
            __handler_.detach(at)
        }
        (__msg_ is __Msg_MemNet_.Route) -> {
            val from = (__msg_ as __Msg_MemNet_.Route).from
            val to = (__msg_ as __Msg_MemNet_.Route).to
            val out = (__msg_ as __Msg_MemNet_.Route).out
            __handler_.route(from, to, out)
        }
        (__msg_ is __Msg_MemNet_.Partition) -> {
            val a = (__msg_ as __Msg_MemNet_.Partition).a
            val b = (__msg_ as __Msg_MemNet_.Partition).b
            __handler_.partition(a, b)
        }
        (__msg_ is __Msg_MemNet_.Heal) -> {
            val a = (__msg_ as __Msg_MemNet_.Heal).a
            val b = (__msg_ as __Msg_MemNet_.Heal).b
            __handler_.heal(a, b)
        }
        (__msg_ is __Msg_MemNet_.Kill) -> {
            val node = (__msg_ as __Msg_MemNet_.Kill).node
            __handler_.kill(node)
        }
        (__msg_ is __Msg_MemNet_.Delivered) -> {
            val out = (__msg_ as __Msg_MemNet_.Delivered).out
            __handler_.delivered(out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

