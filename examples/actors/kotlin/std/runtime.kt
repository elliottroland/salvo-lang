package salvo.std.runtime

val __module_use0_: __Platform_HostRuntime_ by kotlin.lazy {
    val __module_use0_: __Platform_HostRuntime_ = __Platform_HostRuntime_()
    __module_use0_
}

val __module_use0_0_: RuntimeHost by kotlin.lazy {
    val __module_use0_0_: RuntimeHost = __module_use0_
    __module_use0_0_
}

val __module_use1_: Scheduler by kotlin.lazy {
    val __module_use1_: Scheduler = Scheduler()
    __module_use1_
}

val __module_use1_0_: SchedTable by kotlin.lazy {
    val __lock___module_use1__ = java.util.concurrent.locks.ReentrantLock()
    val __module_use1_0_: SchedTable = __Mon_SchedTable_(__module_use1_, __lock___module_use1__)
    __module_use1_0_
}

fun thisParkerPlatform_(): salvo.platform.std.runtime.Parker = salvo.platform.std.runtime.thisParker()

fun parkPlatform_(p: salvo.platform.std.runtime.Parker) = salvo.platform.std.runtime.park(p)

fun parkNanosPlatform_(p: salvo.platform.std.runtime.Parker, nanos: Long) = salvo.platform.std.runtime.parkNanos(p, nanos)

fun unparkPlatform_(p: salvo.platform.std.runtime.Parker) = salvo.platform.std.runtime.unpark(p)

fun startThreadPlatform_(body: () -> Unit) = salvo.platform.std.runtime.startThread(body)

fun guardedPlatform_(body: () -> Unit): String? = salvo.platform.std.runtime.guarded(body)

fun trapBoundaryPlatform_(body: () -> String?): String? = salvo.platform.std.runtime.trapBoundary(body)

fun trapBoundaryOncePlatform_(body: () -> String?): String? = salvo.platform.std.runtime.trapBoundaryOnce(body)

interface RuntimeHost {
    fun secureBits(): Long
    fun report(line: String)
    fun monoNanos(): Long
}

class __Mon_RuntimeHost_(
    private val inner: RuntimeHost,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : RuntimeHost {
    override fun secureBits(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.secureBits() } finally { lock.unlock() }
    }
    override fun report(line: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.report(line) } finally { lock.unlock() }
    }
    override fun monoNanos(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.monoNanos() } finally { lock.unlock() }
    }
}

interface RuntimeHostPlatform {
    fun secureBits(): Long
    fun report(line: String)
    fun monoNanos(): Long
}

open class __Platform_RuntimeHost_(private val impl: RuntimeHostPlatform) : RuntimeHost {
    override fun secureBits(): Long = impl.secureBits()
    override fun report(line: String) = impl.report(line)
    override fun monoNanos(): Long = impl.monoNanos()
}


class __Platform_HostRuntime_() : __Platform_RuntimeHost_(salvo.platform.std.runtime.HostRuntime())

fun freshBits(): Long {
    if (__module_use1_0_.isVirtual()) {
        return __module_use1_0_.randomBits()
    }
    return __module_use0_0_.secureBits()
}

fun nowNanos(): Long {
    if (__module_use1_0_.isVirtual()) {
        return __module_use1_0_.virtualNow()
    }
    return __module_use0_0_.monoNanos()
}

fun<T> erasePlatform_(v: T): salvo.platform.std.runtime.Dyn = salvo.platform.std.runtime.erase(v)

fun<T> unerasePlatform_(d: salvo.platform.std.runtime.Dyn): T = salvo.platform.std.runtime.unerase(d)

fun dropDynPlatform_(d: salvo.platform.std.runtime.Dyn) = salvo.platform.std.runtime.dropDyn(d)

fun bodyOfPlatform_(f: (Int, Long, salvo.platform.std.runtime.Dyn) -> Unit): salvo.platform.std.runtime.Body = salvo.platform.std.runtime.bodyOf(f)

fun activatePlatform_(b: salvo.platform.std.runtime.Body, kind: Int, slot: Long, value: salvo.platform.std.runtime.Dyn): Ran = salvo.platform.std.runtime.activate(b, kind, slot, value)

fun dropBodyPlatform_(b: salvo.platform.std.runtime.Body) = salvo.platform.std.runtime.dropBody(b)

fun grantedPlatform_(addr: Int, pool: Int, from: Long) = salvo.platform.std.runtime.granted(addr, pool, from)

fun flushFramesPlatform_() = salvo.platform.std.runtime.flushFrames()

fun exitProcessPlatform_(code: Int): Nothing = salvo.platform.std.runtime.exitProcess(code)

data class Ran(
    val body: salvo.platform.std.runtime.Body,
    val fault: String?,
)

fun dropRan(r: Ran) {
    val __destructured__1_: Ran = r
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    val fault: String? = __destructured__1_.fault
    salvo.std.runtime.dropBodyPlatform_(body)
}

fun<T> slotOfPlatform_(v: T): salvo.platform.std.runtime.Slot<T> = salvo.platform.std.runtime.slotOf(v)

fun<T> slotEmptyPlatform_(): salvo.platform.std.runtime.Slot<T> = salvo.platform.std.runtime.slotEmpty()

fun<T> slotTakePlatform_(s: salvo.platform.std.runtime.Slot<T>): T? = salvo.platform.std.runtime.slotTake(s)

fun<T> slotPutPlatform_(s: salvo.platform.std.runtime.Slot<T>, v: T) = salvo.platform.std.runtime.slotPut(s, v)

fun<T> dropSlotPlatform_(s: salvo.platform.std.runtime.Slot<T>) = salvo.platform.std.runtime.dropSlot(s)

fun herePoolPlatform_(): Int = salvo.platform.std.runtime.herePool()

fun hereActorPlatform_(): Int = salvo.platform.std.runtime.hereActor()

fun setHerePlatform_(pool: Int, actor: Int) = salvo.platform.std.runtime.setHere(pool, actor)

fun mainPool(): Int {
    return 0
}

fun noFrame(): Int {
    return (-1)
}

fun taskFrame(): Int {
    return (-2)
}

data class Delivered(
    val msg: salvo.platform.std.runtime.Dyn,
    val from: Long,
)

data class Answered(
    val slot: Long,
    val value: salvo.platform.std.runtime.Dyn,
)

data class Reported(
    val reason: String,
)

object __Codec_Reported_ : salvo.WireCodec<Reported> {
    override fun enc(v: Reported, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): Reported = Reported(salvo.StrCodec.dec(inp))
}

fun dropDelivered(d: Delivered) {
    val __destructured__1_: Delivered = d
    val msg: salvo.platform.std.runtime.Dyn = __destructured__1_.msg
    val from: Long = __destructured__1_.from
    salvo.std.runtime.dropDynPlatform_(msg)
}

fun dropAnswered(a: Answered) {
    val __destructured__1_: Answered = a
    val slot: Long = __destructured__1_.slot
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    salvo.std.runtime.dropDynPlatform_(value)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun dropEntry(e: salvo.Union3<Delivered, Answered, Reported>) {
    if ((e is salvo.Union3.U1<*, *, *>)) {
        val d: Delivered = ((e as salvo.Union3.U1<*, *, *>).value as Delivered)
        salvo.std.runtime.dropDelivered(d)
    } else if ((e is salvo.Union3.U2<*, *, *>)) {
        val a: Answered = ((e as salvo.Union3.U2<*, *, *>).value as Answered)
        salvo.std.runtime.dropAnswered(a)
    } else {
    }
}

data class ActorRec(
    var body: salvo.platform.std.runtime.Slot<salvo.platform.std.runtime.Body>,
    var pool: Int,
    var bound: Int,
    var queue: salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>,
    var slots: salvo.platform.std.core.deque.MutDeque<Long>,
    var userLen: Int,
    var gate: Long?,
    var running: Boolean,
    var dead: Boolean,
    var exitReason: String,
    var blocked: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>,
    var watchers: salvo.platform.std.core.list.MutList<Token>,
    var owed: Int,
    var ready: Boolean,
    var proxy: Boolean,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun dropActorRec(a: ActorRec) {
    val __destructured__1_: ActorRec = a
    val body: salvo.platform.std.runtime.Slot<salvo.platform.std.runtime.Body> = __destructured__1_.body
    val pool: Int = __destructured__1_.pool
    val bound: Int = __destructured__1_.bound
    val queue: salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>> = (__destructured__1_.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>)
    val slots: salvo.platform.std.core.deque.MutDeque<Long> = (__destructured__1_.slots as salvo.platform.std.core.deque.MutDeque<Long>)
    val userLen: Int = __destructured__1_.userLen
    val gate: Long? = __destructured__1_.gate
    val running: Boolean = __destructured__1_.running
    val dead: Boolean = __destructured__1_.dead
    val exitReason: String = __destructured__1_.exitReason
    val blocked: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker> = (__destructured__1_.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>)
    val watchers: salvo.platform.std.core.list.MutList<Token> = (__destructured__1_.watchers as salvo.platform.std.core.list.MutList<Token>)
    val owed: Int = __destructured__1_.owed
    val ready: Boolean = __destructured__1_.ready
    val proxy: Boolean = __destructured__1_.proxy
    salvo.std.runtime.dropSlotPlatform_(body)
    salvo.std.core.deque.drain(Unit, queue, fun(__leff0_: Unit, e: salvo.Union3<Delivered, Answered, Reported>) {
        return salvo.std.runtime.dropEntry(e)
    })
    salvo.std.core.list.drain(Unit, watchers, fun(__leff0_: Unit, t: Token) {
        return salvo.std.runtime.dropToken(t)
    })
}

data class WaiterRec(
    var pool: Int,
    var value: salvo.platform.std.runtime.Slot<salvo.platform.std.runtime.Dyn>,
    var filled: Boolean,
    var parker: salvo.platform.std.runtime.Parker?,
    var waiting: Int,
    var waitingActor: Int,
    var slot: Long,
)

fun dropWaiterRec(w: WaiterRec) {
    val __destructured__1_: WaiterRec = w
    val pool: Int = __destructured__1_.pool
    val value: salvo.platform.std.runtime.Slot<salvo.platform.std.runtime.Dyn> = __destructured__1_.value
    val filled: Boolean = __destructured__1_.filled
    val parker: salvo.platform.std.runtime.Parker? = __destructured__1_.parker
    val waiting: Int = __destructured__1_.waiting
    val waitingActor: Int = __destructured__1_.waitingActor
    val slot: Long = __destructured__1_.slot
    salvo.std.runtime.dropSlotPlatform_(value)
}

data class TaskRun(
    val body: salvo.platform.std.runtime.Body,
    val value: salvo.platform.std.runtime.Dyn,
)

fun dropTaskRun(t: TaskRun) {
    val __destructured__1_: TaskRun = t
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    salvo.std.runtime.dropBodyPlatform_(body)
    salvo.std.runtime.dropDynPlatform_(value)
}

data class PoolRec(
    var idle: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>,
    var tasks: salvo.platform.std.core.deque.MutDeque<TaskRun>,
    var ready: salvo.platform.std.core.deque.MutDeque<Int>,
    var sink: Int,
    var owed: Int,
    var dedicated: Boolean,
    var retired: Boolean,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun dropPoolRec(p: PoolRec) {
    val __destructured__1_: PoolRec = p
    val idle: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker> = (__destructured__1_.idle as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>)
    val tasks: salvo.platform.std.core.deque.MutDeque<TaskRun> = (__destructured__1_.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>)
    val ready: salvo.platform.std.core.deque.MutDeque<Int> = (__destructured__1_.ready as salvo.platform.std.core.deque.MutDeque<Int>)
    val sink: Int = __destructured__1_.sink
    val owed: Int = __destructured__1_.owed
    val dedicated: Boolean = __destructured__1_.dedicated
    val retired: Boolean = __destructured__1_.retired
    salvo.std.core.deque.drain(Unit, tasks, fun(__leff0_: Unit, t: TaskRun) {
        return salvo.std.runtime.dropTaskRun(t)
    })
}

data class ToActor(
    val addr: Int,
)

object __Codec_ToActor_ : salvo.WireCodec<ToActor> {
    override fun enc(v: ToActor, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.addr, out)
    }
    override fun dec(inp: salvo.WireIn): ToActor = ToActor(salvo.IntCodec.dec(inp))
}

data class ToWaiter(
    val wid: Int,
)

object __Codec_ToWaiter_ : salvo.WireCodec<ToWaiter> {
    override fun enc(v: ToWaiter, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.wid, out)
    }
    override fun dec(inp: salvo.WireIn): ToWaiter = ToWaiter(salvo.IntCodec.dec(inp))
}

data class ToTask(
    val pool: Int,
    val body: salvo.platform.std.runtime.Body,
)

fun dropToTask(t: ToTask) {
    val __destructured__1_: ToTask = t
    val pool: Int = __destructured__1_.pool
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    salvo.std.runtime.dropBodyPlatform_(body)
}

data class Token(
    val target: salvo.Union3<ToActor, ToWaiter, ToTask>,
    val slot: Long,
    val tracked: Boolean,
)

fun dropToken(t: Token) {
    salvo.std.runtime.answer(t, salvo.std.runtime.erasePlatform_(0))
}

data class WaiterMint(
    val token: Token,
    val wid: Int,
)

fun dropWaiterMint(m: WaiterMint) {
    val __destructured__1_: WaiterMint = m
    val token: Token = __destructured__1_.token
    val wid: Int = __destructured__1_.wid
    salvo.std.runtime.dropToken(token)
}

data class RunActor(
    val addr: Int,
    val pool: Int,
    val kind: Int,
    val slot: Long,
    val value: salvo.platform.std.runtime.Dyn,
    val body: salvo.platform.std.runtime.Body,
)

data class RunTask(
    val pool: Int,
    val body: salvo.platform.std.runtime.Body,
    val value: salvo.platform.std.runtime.Dyn,
)

class Retire

object __Codec_Retire_ : salvo.WireCodec<Retire> {
    override fun enc(v: Retire, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Retire = Retire()
}

fun dropRunActor(a: RunActor) {
    val __destructured__1_: RunActor = a
    val addr: Int = __destructured__1_.addr
    val pool: Int = __destructured__1_.pool
    val kind: Int = __destructured__1_.kind
    val slot: Long = __destructured__1_.slot
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    salvo.std.runtime.dropDynPlatform_(value)
    salvo.std.runtime.dropBodyPlatform_(body)
}

fun dropRunTask(t: RunTask) {
    val __destructured__1_: RunTask = t
    val pool: Int = __destructured__1_.pool
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    salvo.std.runtime.dropBodyPlatform_(body)
    salvo.std.runtime.dropDynPlatform_(value)
}

class Sent

object __Codec_Sent_ : salvo.WireCodec<Sent> {
    override fun enc(v: Sent, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Sent = Sent()
}

class Dead

object __Codec_Dead_ : salvo.WireCodec<Dead> {
    override fun enc(v: Dead, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Dead = Dead()
}

data class Full(
    val msg: salvo.platform.std.runtime.Dyn,
)

data class Remote(
    val msg: salvo.platform.std.runtime.Dyn,
)

fun dropRemote(r: Remote) {
    val __destructured__1_: Remote = r
    val msg: salvo.platform.std.runtime.Dyn = __destructured__1_.msg
    salvo.std.runtime.dropDynPlatform_(msg)
}

fun dropFull(f: Full) {
    val __destructured__1_: Full = f
    val msg: salvo.platform.std.runtime.Dyn = __destructured__1_.msg
    salvo.std.runtime.dropDynPlatform_(msg)
}

data class IdleHook(
    val pool: Int,
    val token: Token,
)

fun dropIdleHook(h: IdleHook) {
    val __destructured__1_: IdleHook = h
    val pool: Int = __destructured__1_.pool
    val token: Token = __destructured__1_.token
    salvo.std.runtime.dropToken(token)
}

data class Got(
    val value: salvo.platform.std.runtime.Dyn,
)

class Sleep

object __Codec_Sleep_ : salvo.WireCodec<Sleep> {
    override fun enc(v: Sleep, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Sleep = Sleep()
}

class Again

object __Codec_Again_ : salvo.WireCodec<Again> {
    override fun enc(v: Again, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Again = Again()
}

data class Stuck(
    val report: String,
)

object __Codec_Stuck_ : salvo.WireCodec<Stuck> {
    override fun enc(v: Stuck, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.report, out)
    }
    override fun dec(inp: salvo.WireIn): Stuck = Stuck(salvo.StrCodec.dec(inp))
}

fun dropGot(g: Got) {
    val __destructured__1_: Got = g
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    salvo.std.runtime.dropDynPlatform_(value)
}

interface SchedTable {
    fun newPool(sink: Int, dedicated: Boolean): Int
    fun newActor(pool: Int, bound: Int, body: salvo.platform.std.runtime.Body): Int
    fun enqueue(addr: Int, msg: salvo.platform.std.runtime.Dyn, waiter: salvo.platform.std.runtime.Parker): salvo.Union4<Sent, Dead, Full, Remote>
    fun setProxy(addr: Int)
    fun enqueueRemote(addr: Int, msg: salvo.platform.std.runtime.Dyn, from: Long): Boolean
    fun kill(addr: Int, reason: String)
    fun mintActor(addr: Int, gated: Boolean): Token
    fun mintTask(pool: Int, body: salvo.platform.std.runtime.Body): Token
    fun mintWaiter(pool: Int): WaiterMint
    fun deliver(t: Token, value: salvo.platform.std.runtime.Dyn)
    fun watchActor(addr: Int, t: Token)
    fun idleHook(pool: Int, t: Token)
    fun nextWork(pool: Int, idle: salvo.platform.std.runtime.Parker): salvo.Union3<RunActor, RunTask, Retire>?
    fun retiredWorkers(): Int
    fun waiterRecords(): Int
    fun waitStep(wid: Int, pool: Int, own: Int, frame: Int, me: salvo.platform.std.runtime.Parker): salvo.Union6<Got, RunActor, RunTask, Sleep, Again, Stuck>
    fun finish(addr: Int, body: salvo.platform.std.runtime.Body, fault: String?)
    fun taskDone(pool: Int, fault: String?)
    fun poolOfActor(addr: Int): Int
    fun poolOfWaiter(wid: Int): Int
    fun external(delta: Int)
    fun room(addr: Int): Int
    fun isDead(addr: Int): Boolean
    fun queued(addr: Int): Int
    fun goVirtual(seed: Long)
    fun isVirtual(): Boolean
    fun virtualNow(): Long
    fun advanceTo(at: Long)
    fun randomBits(): Long
    fun randomUnit(): Double
    fun clockHook(t: Token)
    fun virtualWork(own: Int): salvo.Union2<RunActor, RunTask>?
}

class __Mon_SchedTable_(
    private val inner: SchedTable,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : SchedTable {
    override fun newPool(sink: Int, dedicated: Boolean): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.newPool(sink, dedicated) } finally { lock.unlock() }
    }
    override fun newActor(pool: Int, bound: Int, body: salvo.platform.std.runtime.Body): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.newActor(pool, bound, body) } finally { lock.unlock() }
    }
    override fun enqueue(addr: Int, msg: salvo.platform.std.runtime.Dyn, waiter: salvo.platform.std.runtime.Parker): salvo.Union4<Sent, Dead, Full, Remote> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.enqueue(addr, msg, waiter) } finally { lock.unlock() }
    }
    override fun setProxy(addr: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.setProxy(addr) } finally { lock.unlock() }
    }
    override fun enqueueRemote(addr: Int, msg: salvo.platform.std.runtime.Dyn, from: Long): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.enqueueRemote(addr, msg, from) } finally { lock.unlock() }
    }
    override fun kill(addr: Int, reason: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.kill(addr, reason) } finally { lock.unlock() }
    }
    override fun mintActor(addr: Int, gated: Boolean): Token {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.mintActor(addr, gated) } finally { lock.unlock() }
    }
    override fun mintTask(pool: Int, body: salvo.platform.std.runtime.Body): Token {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.mintTask(pool, body) } finally { lock.unlock() }
    }
    override fun mintWaiter(pool: Int): WaiterMint {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.mintWaiter(pool) } finally { lock.unlock() }
    }
    override fun deliver(t: Token, value: salvo.platform.std.runtime.Dyn) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.deliver(t, value) } finally { lock.unlock() }
    }
    override fun watchActor(addr: Int, t: Token) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.watchActor(addr, t) } finally { lock.unlock() }
    }
    override fun idleHook(pool: Int, t: Token) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.idleHook(pool, t) } finally { lock.unlock() }
    }
    override fun nextWork(pool: Int, idle: salvo.platform.std.runtime.Parker): salvo.Union3<RunActor, RunTask, Retire>? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.nextWork(pool, idle) } finally { lock.unlock() }
    }
    override fun retiredWorkers(): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.retiredWorkers() } finally { lock.unlock() }
    }
    override fun waiterRecords(): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.waiterRecords() } finally { lock.unlock() }
    }
    override fun waitStep(wid: Int, pool: Int, own: Int, frame: Int, me: salvo.platform.std.runtime.Parker): salvo.Union6<Got, RunActor, RunTask, Sleep, Again, Stuck> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.waitStep(wid, pool, own, frame, me) } finally { lock.unlock() }
    }
    override fun finish(addr: Int, body: salvo.platform.std.runtime.Body, fault: String?) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.finish(addr, body, fault) } finally { lock.unlock() }
    }
    override fun taskDone(pool: Int, fault: String?) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.taskDone(pool, fault) } finally { lock.unlock() }
    }
    override fun poolOfActor(addr: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.poolOfActor(addr) } finally { lock.unlock() }
    }
    override fun poolOfWaiter(wid: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.poolOfWaiter(wid) } finally { lock.unlock() }
    }
    override fun external(delta: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.external(delta) } finally { lock.unlock() }
    }
    override fun room(addr: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.room(addr) } finally { lock.unlock() }
    }
    override fun isDead(addr: Int): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.isDead(addr) } finally { lock.unlock() }
    }
    override fun queued(addr: Int): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.queued(addr) } finally { lock.unlock() }
    }
    override fun goVirtual(seed: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.goVirtual(seed) } finally { lock.unlock() }
    }
    override fun isVirtual(): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.isVirtual() } finally { lock.unlock() }
    }
    override fun virtualNow(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.virtualNow() } finally { lock.unlock() }
    }
    override fun advanceTo(at: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.advanceTo(at) } finally { lock.unlock() }
    }
    override fun randomBits(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.randomBits() } finally { lock.unlock() }
    }
    override fun randomUnit(): Double {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.randomUnit() } finally { lock.unlock() }
    }
    override fun clockHook(t: Token) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.clockHook(t) } finally { lock.unlock() }
    }
    override fun virtualWork(own: Int): salvo.Union2<RunActor, RunTask>? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.virtualWork(own) } finally { lock.unlock() }
    }
}

class Scheduler : SchedTable {
    var actors: salvo.platform.std.core.list.MutList<ActorRec> = mutableListOf<ActorRec>()
    var waiters: salvo.platform.std.core.list.MutList<WaiterRec> = mutableListOf<WaiterRec>()
    var freeWaiters: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    var pools: salvo.platform.std.core.list.MutList<PoolRec> = mutableListOf<PoolRec>()
    var idleHooks: salvo.platform.std.core.list.MutList<IdleHook> = mutableListOf<IdleHook>()
    var nextSlot: Long = 0L
    var active: Int = 0
    var parkedFrames: Int = 0
    var mainWaits: Int = 0
    var externals: Int = 0
    var retired: Int = 0
    var virtualMode: Boolean = false
    var vnow: Long = 0L
    var rng: Long = 1L
    var rngSeeded: Boolean = false
    var clockHooks: salvo.platform.std.core.list.MutList<Token> = mutableListOf<Token>()
    init {
        salvo.std.core.list.addPlatform_(pools, PoolRec(idle = mutableListOf<salvo.platform.std.runtime.Parker>(), tasks = salvo.std.core.deque.mutDequeOf(), ready = salvo.std.core.deque.mutDequeOf(), sink = (-1), owed = 0, dedicated = false, retired = false))
    }
    override fun newPool(sink: Int, dedicated: Boolean): Int {
        salvo.std.core.list.addPlatform_(pools, PoolRec(idle = mutableListOf<salvo.platform.std.runtime.Parker>(), tasks = salvo.std.core.deque.mutDequeOf(), ready = salvo.std.core.deque.mutDequeOf(), sink = sink, owed = 0, dedicated = dedicated, retired = false))
        return (salvo.std.core.list.sizePlatform_(pools) - 1)
    }
    override fun newActor(pool: Int, bound: Int, body: salvo.platform.std.runtime.Body): Int {
        salvo.std.core.list.addPlatform_(actors, ActorRec(body = salvo.std.runtime.slotOfPlatform_(body), pool = pool, bound = bound, queue = salvo.std.core.deque.mutDequeOf(), slots = salvo.std.core.deque.mutDequeOf(), userLen = 0, gate = null, running = false, dead = false, exitReason = "", blocked = mutableListOf<salvo.platform.std.runtime.Parker>(), watchers = mutableListOf<Token>(), owed = 0, ready = false, proxy = false))
        return (salvo.std.core.list.sizePlatform_(actors) - 1)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun enqueue(addr: Int, msg: salvo.platform.std.runtime.Dyn, waiter: salvo.platform.std.runtime.Parker): salvo.Union4<Sent, Dead, Full, Remote> {
        if (((addr < 0) || (addr >= salvo.std.core.list.sizePlatform_(actors)))) {
            salvo.std.runtime.dropDynPlatform_(msg)
            return salvo.Union4.U2<Sent, Dead, Full, Remote>(Dead())
        }
        var a: ActorRec = kotlin.run {
            val __pick1_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: ActorRec = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:884:38")
                }
            }
        }
        if (a.dead) {
            salvo.std.runtime.dropDynPlatform_(msg)
            return salvo.Union4.U2<Sent, Dead, Full, Remote>(Dead())
        }
        if (a.proxy) {
            return salvo.Union4.U4<Sent, Dead, Full, Remote>(Remote(msg = msg))
        }
        if ((a.userLen >= a.bound)) {
            salvo.std.core.list.addPlatform_((a.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>), waiter)
            return salvo.Union4.U3<Sent, Dead, Full, Remote>(Full(msg = msg))
        }
        val e: salvo.Union3<Delivered, Answered, Reported> = salvo.Union3.U1<Delivered, Answered, Reported>(Delivered(msg = msg, from = ((-1)).toLong()))
        salvo.std.core.deque.addLastPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>), e)
        salvo.std.core.deque.addLastPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), ((-1)).toLong())
        a.userLen = (a.userLen + 1)
        if (salvo.std.runtime.markReady(a, pools, addr)) {
            val pool: Int = a.pool
            salvo.std.runtime.wakePool(pools, pool)
        }
        return salvo.Union4.U1<Sent, Dead, Full, Remote>(Sent())
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun enqueueRemote(addr: Int, msg: salvo.platform.std.runtime.Dyn, from: Long): Boolean {
        if (((addr < 0) || (addr >= salvo.std.core.list.sizePlatform_(actors)))) {
            salvo.std.runtime.dropDynPlatform_(msg)
            return false
        }
        var a: ActorRec = kotlin.run {
            val __pick2_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick2_ != null) -> {
                    val __pick2__1_: ActorRec = __pick2_!!
                    __pick2__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:912:38")
                }
            }
        }
        if (a.dead) {
            salvo.std.runtime.dropDynPlatform_(msg)
            return false
        }
        val e: salvo.Union3<Delivered, Answered, Reported> = salvo.Union3.U1<Delivered, Answered, Reported>(Delivered(msg = msg, from = from))
        salvo.std.core.deque.addLastPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>), e)
        salvo.std.core.deque.addLastPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), ((-1)).toLong())
        a.userLen = (a.userLen + 1)
        if (salvo.std.runtime.markReady(a, pools, addr)) {
            val pool: Int = a.pool
            salvo.std.runtime.wakePool(pools, pool)
        }
        return true
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun kill(addr: Int, reason: String) {
        var a: ActorRec = kotlin.run {
            val __pick3_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick3_ != null) -> {
                    val __pick3__1_: ActorRec = __pick3_!!
                    __pick3__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:929:38")
                }
            }
        }
        if (a.dead) {
            return
        }
        a.dead = true
        a.exitReason = reason
        while (true) {
            val __subject__2_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeFirstPlatform_((a.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>))
            if (!((__subject__2_ != null))) {
                break
            }
            val b: salvo.platform.std.runtime.Parker = __subject__2_!!
            salvo.std.runtime.unparkPlatform_(b)
        }
        val watchers: salvo.platform.std.core.list.MutList<Token> = mutableListOf<Token>()
        while (true) {
            val __subject__3_: Token? = salvo.std.core.list.removeFirstPlatform_((a.watchers as salvo.platform.std.core.list.MutList<Token>))
            if (!((__subject__3_ != null))) {
                break
            }
            val t: Token = __subject__3_!!
            salvo.std.core.list.addPlatform_(watchers, t)
        }
        while (true) {
            val __subject__4_: Token? = salvo.std.core.list.removeFirstPlatform_(watchers)
            if (!((__subject__4_ != null))) {
                break
            }
            val t: Token = __subject__4_!!
            salvo.std.runtime.deliverTo(actors, waiters, pools, t, salvo.std.runtime.erasePlatform_(salvo.std.core.actor.Exit(reason = reason)))
        }
        salvo.std.core.list.drain(Unit, watchers, fun(__leff0_: Unit, t: Token) {
            return salvo.std.runtime.dropToken(t)
        })
    }
    override fun mintActor(addr: Int, gated: Boolean): Token {
        nextSlot = (nextSlot + 1L)
        val slot: Long = nextSlot
        var a: ActorRec = kotlin.run {
            val __pick4_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick4_ != null) -> {
                    val __pick4__1_: ActorRec = __pick4_!!
                    __pick4__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:951:38")
                }
            }
        }
        if (gated) {
            a.gate = slot
        }
        a.owed = (a.owed + 1)
        return Token(target = salvo.Union3.U1<ToActor, ToWaiter, ToTask>(ToActor(addr = addr)), slot = slot, tracked = true)
    }
    override fun mintTask(pool: Int, body: salvo.platform.std.runtime.Body): Token {
        nextSlot = (nextSlot + 1L)
        var p: PoolRec = kotlin.run {
            val __pick5_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick5_ != null) -> {
                    val __pick5__1_: PoolRec = __pick5_!!
                    __pick5__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:961:37")
                }
            }
        }
        p.owed = (p.owed + 1)
        return Token(target = salvo.Union3.U3<ToActor, ToWaiter, ToTask>(ToTask(pool = pool, body = body)), slot = nextSlot, tracked = true)
    }
    override fun mintWaiter(pool: Int): WaiterMint {
        var p: PoolRec = kotlin.run {
            val __pick6_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick6_ != null) -> {
                    val __pick6__1_: PoolRec = __pick6_!!
                    __pick6__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:967:37")
                }
            }
        }
        p.owed = (p.owed + 1)
        nextSlot = (nextSlot + 1L)
        val wid: Int = salvo.std.runtime.reuseWaiter(waiters, freeWaiters, pool, nextSlot)
        val t: Token = Token(target = salvo.Union3.U2<ToActor, ToWaiter, ToTask>(ToWaiter(wid = wid)), slot = nextSlot, tracked = true)
        return WaiterMint(token = t, wid = wid)
    }
    override fun deliver(t: Token, value: salvo.platform.std.runtime.Dyn) {
        salvo.std.runtime.deliverTo(actors, waiters, pools, t, value)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun watchActor(addr: Int, t: Token) {
        val watch: Token = salvo.std.runtime.untrack(actors, waiters, pools, t)
        val a: ActorRec = kotlin.run {
            val __pick7_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick7_ != null) -> {
                    val __pick7__1_: ActorRec = __pick7_!!
                    __pick7__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:981:38")
                }
            }
        }
        if (a.dead) {
            val reason: String = a.exitReason
            salvo.std.runtime.deliverTo(actors, waiters, pools, watch, salvo.std.runtime.erasePlatform_(salvo.std.core.actor.Exit(reason = reason)))
            return
        }
        salvo.std.core.list.addPlatform_((a.watchers as salvo.platform.std.core.list.MutList<Token>), watch)
    }
    override fun idleHook(pool: Int, t: Token) {
        val hook: Token = salvo.std.runtime.untrack(actors, waiters, pools, t)
        salvo.std.core.list.addPlatform_(idleHooks, IdleHook(pool = pool, token = hook))
        salvo.std.runtime.wakeAllPools(pools)
    }
    override fun waiterRecords(): Int {
        return salvo.std.core.list.sizePlatform_(waiters)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun nextWork(pool: Int, idle: salvo.platform.std.runtime.Parker): salvo.Union3<RunActor, RunTask, Retire>? {
        if (kotlin.run {
            val __proj__2_: PoolRec = kotlin.run {
                val __pick8_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
                when {
                    (__pick8_ != null) -> {
                        val __pick8__1_: PoolRec = __pick8_!!
                        __pick8__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1001:33")
                    }
                }
            }
            __proj__2_.retired
        }) {
            retired = (retired + 1)
            return salvo.Union3.U3<RunActor, RunTask, Retire>(Retire())
        }
        val w: salvo.Union2<RunActor, RunTask>? = salvo.std.runtime.takeWork(actors, pools, pool, (-1))
        if ((w is salvo.Union2.U1<*, *>)) {
            val ra: RunActor = ((w as salvo.Union2.U1<*, *>).value as RunActor)
            active = (active + 1)
            return salvo.Union3.U1<RunActor, RunTask, Retire>(ra)
        }
        if ((w is salvo.Union2.U2<*, *>)) {
            val rt: RunTask = ((w as salvo.Union2.U2<*, *>).value as RunTask)
            active = (active + 1)
            return salvo.Union3.U2<RunActor, RunTask, Retire>(rt)
        }
        val p: PoolRec = kotlin.run {
            val __pick9_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick9_ != null) -> {
                    val __pick9__3_: PoolRec = __pick9_!!
                    __pick9__3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1014:37")
                }
            }
        }
        salvo.std.core.list.addPlatform_((p.idle as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>), idle)
        if (((active == parkedFrames) && salvo.std.runtime.quiet(actors, waiters, pools, externals))) {
            if ((!((salvo.std.core.list.sizePlatform_(idleHooks) == 0)) && (active == 0))) {
                salvo.std.runtime.fireIdle(actors, waiters, pools, idleHooks)
            }
            salvo.std.runtime.wakeWaiters(waiters)
        }
        return null
    }
    override fun retiredWorkers(): Int {
        return retired
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun waitStep(wid: Int, pool: Int, own: Int, frame: Int, me: salvo.platform.std.runtime.Parker): salvo.Union6<Got, RunActor, RunTask, Sleep, Again, Stuck> {
        var w: WaiterRec = kotlin.run {
            val __pick10_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, wid)
            when {
                (__pick10_ != null) -> {
                    val __pick10__1_: WaiterRec = __pick10_!!
                    __pick10__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1035:38")
                }
            }
        }
        if ((w.waiting == 0)) {
            w.waiting = frame
            w.waitingActor = own
            if ((frame == 1)) {
                parkedFrames = (parkedFrames + 1)
            } else {
                mainWaits = (mainWaits + 1)
            }
        }
        val got: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.slotTakePlatform_(w.value)
        if ((got != null)) {
            val v: salvo.platform.std.runtime.Dyn = got!!
            w.filled = false
            w.parker = null
            if ((w.waiting == 1)) {
                parkedFrames = (parkedFrames - 1)
            } else {
                mainWaits = (mainWaits - 1)
            }
            w.waiting = 0
            w.waitingActor = (-1)
            salvo.std.core.list.addPlatform_(freeWaiters, wid)
            salvo.std.runtime.wakePool(pools, pool)
            return salvo.Union6.U1<Got, RunActor, RunTask, Sleep, Again, Stuck>(Got(value = v))
        }
        val work: salvo.Union2<RunActor, RunTask>? = salvo.std.runtime.takeFor(actors, pools, pool, own, virtualMode)
        if ((work is salvo.Union2.U1<*, *>)) {
            val ra: RunActor = ((work as salvo.Union2.U1<*, *>).value as RunActor)
            active = (active + 1)
            return salvo.Union6.U2<Got, RunActor, RunTask, Sleep, Again, Stuck>(ra)
        }
        if ((work is salvo.Union2.U2<*, *>)) {
            val rt: RunTask = ((work as salvo.Union2.U2<*, *>).value as RunTask)
            active = (active + 1)
            return salvo.Union6.U3<Got, RunActor, RunTask, Sleep, Again, Stuck>(rt)
        }
        val q: Boolean = salvo.std.runtime.quiet(actors, waiters, pools, externals)
        if (((virtualMode && (salvo.std.core.list.sizePlatform_(clockHooks) > 0)) && q)) {
            salvo.std.runtime.fireClock(actors, waiters, pools, clockHooks)
            return salvo.Union6.U5<Got, RunActor, RunTask, Sleep, Again, Stuck>(Again())
        }
        if (((!((salvo.std.core.list.sizePlatform_(idleHooks) == 0)) && (active == 0)) && q)) {
            salvo.std.runtime.fireIdle(actors, waiters, pools, idleHooks)
            return salvo.Union6.U5<Got, RunActor, RunTask, Sleep, Again, Stuck>(Again())
        }
        if ((virtualMode || (((active == parkedFrames) && (mainWaits > 0)) && q))) {
            return salvo.Union6.U6<Got, RunActor, RunTask, Sleep, Again, Stuck>(Stuck(report = salvo.std.runtime.deadlockReport(actors, waiters, own)))
        }
        var parked: WaiterRec = kotlin.run {
            val __pick11_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, wid)
            when {
                (__pick11_ != null) -> {
                    val __pick11__2_: WaiterRec = __pick11_!!
                    __pick11__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1094:43")
                }
            }
        }
        parked.parker = me
        val p: PoolRec = kotlin.run {
            val __pick12_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick12_ != null) -> {
                    val __pick12__3_: PoolRec = __pick12_!!
                    __pick12__3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1096:37")
                }
            }
        }
        salvo.std.core.list.addPlatform_((p.idle as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>), me)
        return salvo.Union6.U4<Got, RunActor, RunTask, Sleep, Again, Stuck>(Sleep())
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun finish(addr: Int, body: salvo.platform.std.runtime.Body, fault: String?) {
        active = (active - 1)
        var a: ActorRec = kotlin.run {
            val __pick13_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick13_ != null) -> {
                    val __pick13__1_: ActorRec = __pick13_!!
                    __pick13__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1103:38")
                }
            }
        }
        a.running = false
        if ((fault == null)) {
            salvo.std.runtime.slotPutPlatform_(a.body, body)
            val _again: Boolean = salvo.std.runtime.markReady(a, pools, addr)
            return
        }
        salvo.std.runtime.dropBodyPlatform_(body)
        val fault__2_: String = fault!!
        val reason: String = fault__2_
        a.dead = true
        a.exitReason = reason
        a.gate = null
        a.userLen = 0
        while (true) {
            if (!((salvo.std.core.deque.sizePlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>)) > 0))) {
                break
            }
            val entry: salvo.Union3<Delivered, Answered, Reported>? = salvo.std.core.deque.removeFirstPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>))
            (if (!(!((entry == null)))) throw AssertionError("salvo: assertion failed at std.runtime:1120:13") else Unit)
            val entry__3_: salvo.Union3<Delivered, Answered, Reported> = entry!!
            salvo.std.runtime.dropEntry(entry__3_)
        }
        while (true) {
            if (!((salvo.std.core.deque.sizePlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>)) > 0))) {
                break
            }
            val _s: Long? = salvo.std.core.deque.removeFirstPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>))
        }
        while (true) {
            val __subject__4_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeFirstPlatform_((a.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>))
            if (!((__subject__4_ != null))) {
                break
            }
            val b: salvo.platform.std.runtime.Parker = __subject__4_!!
            salvo.std.runtime.unparkPlatform_(b)
        }
        val pool: Int = a.pool
        val watchers: salvo.platform.std.core.list.MutList<Token> = mutableListOf<Token>()
        while (true) {
            val __subject__5_: Token? = salvo.std.core.list.removeFirstPlatform_((a.watchers as salvo.platform.std.core.list.MutList<Token>))
            if (!((__subject__5_ != null))) {
                break
            }
            val t: Token = __subject__5_!!
            salvo.std.core.list.addPlatform_(watchers, t)
        }
        if ((salvo.std.core.list.sizePlatform_(watchers) == 0)) {
            salvo.std.runtime.reportFault(actors, pools, pool, reason)
        }
        while (true) {
            val __subject__6_: Token? = salvo.std.core.list.removeFirstPlatform_(watchers)
            if (!((__subject__6_ != null))) {
                break
            }
            val t: Token = __subject__6_!!
            salvo.std.runtime.deliverTo(actors, waiters, pools, t, salvo.std.runtime.erasePlatform_(salvo.std.core.actor.Exit(reason = reason)))
        }
        salvo.std.core.list.drain(Unit, watchers, fun(__leff0_: Unit, t: Token) {
            return salvo.std.runtime.dropToken(t)
        })
        salvo.std.runtime.retireIfDone(actors, pools, pool)
        salvo.std.runtime.wakeAllPools(pools)
    }
    override fun taskDone(pool: Int, fault: String?) {
        active = (active - 1)
        if ((fault != null)) {
            val reason: String = fault!!
            salvo.std.runtime.reportFault(actors, pools, pool, reason)
        }
        salvo.std.runtime.retireIfDone(actors, pools, pool)
    }
    override fun poolOfActor(addr: Int): Int {
        return kotlin.run {
            val __proj__2_: ActorRec = kotlin.run {
                val __pick14_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
                when {
                    (__pick14_ != null) -> {
                        val __pick14__1_: ActorRec = __pick14_!!
                        __pick14__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1156:43")
                    }
                }
            }
            __proj__2_.pool
        }
    }
    override fun setProxy(addr: Int) {
        var a: ActorRec = kotlin.run {
            val __pick15_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick15_ != null) -> {
                    val __pick15__1_: ActorRec = __pick15_!!
                    __pick15__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1160:38")
                }
            }
        }
        a.proxy = true
    }
    override fun poolOfWaiter(wid: Int): Int {
        return kotlin.run {
            val __proj__2_: WaiterRec = kotlin.run {
                val __pick16_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, wid)
                when {
                    (__pick16_ != null) -> {
                        val __pick16__1_: WaiterRec = __pick16_!!
                        __pick16__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1165:43")
                    }
                }
            }
            __proj__2_.pool
        }
    }
    override fun room(addr: Int): Int {
        val a: ActorRec = kotlin.run {
            val __pick17_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
            when {
                (__pick17_ != null) -> {
                    val __pick17__1_: ActorRec = __pick17_!!
                    __pick17__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1169:38")
                }
            }
        }
        return (a.bound - a.userLen)
    }
    override fun isDead(addr: Int): Boolean {
        return kotlin.run {
            val __proj__2_: ActorRec = kotlin.run {
                val __pick18_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
                when {
                    (__pick18_ != null) -> {
                        val __pick18__1_: ActorRec = __pick18_!!
                        __pick18__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1174:43")
                    }
                }
            }
            __proj__2_.dead
        }
    }
    override fun queued(addr: Int): Int {
        return kotlin.run {
            val __proj__2_: ActorRec = kotlin.run {
                val __pick19_: ActorRec? = salvo.std.core.list.getPlatform_(actors, addr)
                when {
                    (__pick19_ != null) -> {
                        val __pick19__1_: ActorRec = __pick19_!!
                        __pick19__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1178:43")
                    }
                }
            }
            __proj__2_.userLen
        }
    }
    override fun external(delta: Int) {
        externals = (externals + delta)
        if ((externals < 0)) {
            externals = 0
        }
        salvo.std.runtime.wakeAllPools(pools)
    }
    override fun goVirtual(seed: Long) {
        virtualMode = true
        vnow = 0L
        rng = salvo.std.runtime.seedOf(seed)
        salvo.std.runtime.resetAll(actors, pools, idleHooks, clockHooks)
        active = 0
        parkedFrames = 0
        mainWaits = 0
        externals = 0
    }
    override fun isVirtual(): Boolean {
        return virtualMode
    }
    override fun virtualNow(): Long {
        return vnow
    }
    override fun advanceTo(at: Long) {
        if ((at > vnow)) {
            vnow = at
        }
    }
    override fun randomUnit(): Double {
        if ((!(virtualMode) && !(rngSeeded))) {
            rng = salvo.std.runtime.seedOf(__module_use0_0_.secureBits())
            rngSeeded = true
        }
        val hi: Long = salvo.std.runtime.lehmer(rng)
        val lo: Long = salvo.std.runtime.lehmer(hi)
        rng = lo
        val m: Long = 2147483646L
        return (((((hi - 1L) * m) + (lo - 1L))).toDouble() / ((m).toDouble() * (m).toDouble()))
    }
    override fun randomBits(): Long {
        val hi: Long = salvo.std.runtime.lehmer(rng)
        val lo: Long = salvo.std.runtime.lehmer(hi)
        rng = lo
        return ((hi * 2147483647L) + lo)
    }
    override fun clockHook(t: Token) {
        val hook: Token = salvo.std.runtime.untrack(actors, waiters, pools, t)
        salvo.std.core.list.addPlatform_(clockHooks, hook)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun virtualWork(own: Int): salvo.Union2<RunActor, RunTask>? {
        val w: salvo.Union2<RunActor, RunTask>? = salvo.std.runtime.takeFor(actors, pools, 0, own, true)
        if ((w is salvo.Union2.U1<*, *>)) {
            val ra: RunActor = ((w as salvo.Union2.U1<*, *>).value as RunActor)
            active = (active + 1)
            return salvo.Union2.U1<RunActor, RunTask>(ra)
        }
        if ((w is salvo.Union2.U2<*, *>)) {
            val rt: RunTask = ((w as salvo.Union2.U2<*, *>).value as RunTask)
            active = (active + 1)
            return salvo.Union2.U2<RunActor, RunTask>(rt)
        }
        return null
    }
}

fun lehmer(x: Long): Long {
    return ((x * 48271L) % 2147483647L)
}

fun seedOf(seed: Long): Long {
    var s: Long = (seed % 2147483646L)
    if ((s < 0L)) {
        s = (0L - s)
    }
    return (s + 1L)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun resetAll(actors: salvo.platform.std.core.list.MutList<ActorRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, idleHooks: salvo.platform.std.core.list.MutList<IdleHook>, clockHooks: salvo.platform.std.core.list.MutList<Token>) {
    var k: Int = 0
    while (true) {
        if (!((k < salvo.std.core.list.sizePlatform_(actors)))) {
            break
        }
        var a: ActorRec = kotlin.run {
            val __pick20_: ActorRec? = salvo.std.core.list.getPlatform_(actors, k)
            when {
                (__pick20_ != null) -> {
                    val __pick20__1_: ActorRec = __pick20_!!
                    __pick20__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1285:35")
                }
            }
        }
        k = (k + 1)
        a.dead = true
        a.running = false
        a.ready = false
        a.gate = null
        a.userLen = 0
        a.owed = 0
        while (true) {
            if (!((salvo.std.core.deque.sizePlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>)) > 0))) {
                break
            }
            val entry: salvo.Union3<Delivered, Answered, Reported>? = salvo.std.core.deque.removeFirstPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>))
            (if (!(!((entry == null)))) throw AssertionError("salvo: assertion failed at std.runtime:1295:13") else Unit)
            val entry__2_: salvo.Union3<Delivered, Answered, Reported> = entry!!
            salvo.std.runtime.dropEntry(entry__2_)
        }
        while (true) {
            if (!((salvo.std.core.deque.removeFirstPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>)) != null))) {
                break
            }
        }
        while (true) {
            val __subject__3_: Token? = salvo.std.core.list.removeFirstPlatform_((a.watchers as salvo.platform.std.core.list.MutList<Token>))
            if (!((__subject__3_ != null))) {
                break
            }
            val t: Token = __subject__3_!!
            salvo.std.runtime.dropToken(t)
        }
        while (true) {
            if (!((salvo.std.core.list.removeFirstPlatform_((a.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>)) != null))) {
                break
            }
        }
        val __subject__4_: salvo.platform.std.runtime.Body? = salvo.std.runtime.slotTakePlatform_(a.body)
        if ((__subject__4_ != null)) {
            val b: salvo.platform.std.runtime.Body = __subject__4_!!
            salvo.std.runtime.dropBodyPlatform_(b)
        }
    }
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(pools)))) {
            break
        }
        var p: PoolRec = kotlin.run {
            val __pick21_: PoolRec? = salvo.std.core.list.getPlatform_(pools, i)
            when {
                (__pick21_ != null) -> {
                    val __pick21__5_: PoolRec = __pick21_!!
                    __pick21__5_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1309:34")
                }
            }
        }
        while (true) {
            val __subject__6_: TaskRun? = salvo.std.core.deque.removeFirstPlatform_((p.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>))
            if (!((__subject__6_ != null))) {
                break
            }
            val t: TaskRun = __subject__6_!!
            salvo.std.runtime.dropTaskRun(t)
        }
        while (true) {
            if (!((salvo.std.core.deque.removeFirstPlatform_((p.ready as salvo.platform.std.core.deque.MutDeque<Int>)) != null))) {
                break
            }
        }
        p.owed = 0
        if ((i > 0)) {
            p.retired = true
        }
        i = (i + 1)
    }
    while (true) {
        val __subject__7_: IdleHook? = salvo.std.core.list.removeFirstPlatform_(idleHooks)
        if (!((__subject__7_ != null))) {
            break
        }
        val h: IdleHook = __subject__7_!!
        salvo.std.runtime.dropIdleHook(h)
    }
    while (true) {
        val __subject__8_: Token? = salvo.std.core.list.removeFirstPlatform_(clockHooks)
        if (!((__subject__8_ != null))) {
            break
        }
        val t: Token = __subject__8_!!
        salvo.std.runtime.dropToken(t)
    }
}

fun fireClock(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, hooks: salvo.platform.std.core.list.MutList<Token>) {
    val __subject__1_: Token? = salvo.std.core.list.removeFirstPlatform_(hooks)
    if ((__subject__1_ != null)) {
        val t: Token = __subject__1_!!
        salvo.std.runtime.deliverTo(actors, waiters, pools, t, salvo.std.runtime.erasePlatform_(0))
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun takeFor(actors: salvo.platform.std.core.list.MutList<ActorRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int, exclude: Int, any: Boolean): salvo.Union2<RunActor, RunTask>? {
    if (!(any)) {
        return salvo.std.runtime.takeWork(actors, pools, pool, exclude)
    }
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(pools)))) {
            break
        }
        val w: salvo.Union2<RunActor, RunTask>? = salvo.std.runtime.takeWork(actors, pools, i, exclude)
        if ((w is salvo.Union2.U1<*, *>)) {
            val ra: RunActor = ((w as salvo.Union2.U1<*, *>).value as RunActor)
            return salvo.Union2.U1<RunActor, RunTask>(ra)
        }
        if ((w is salvo.Union2.U2<*, *>)) {
            val rt: RunTask = ((w as salvo.Union2.U2<*, *>).value as RunTask)
            return salvo.Union2.U2<RunActor, RunTask>(rt)
        }
        i = (i + 1)
    }
    return null
}

fun untrack(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, t: Token): Token {
    val __destructured__1_: Token = t
    val target: salvo.Union3<ToActor, ToWaiter, ToTask> = __destructured__1_.target
    val slot: Long = __destructured__1_.slot
    val tracked: Boolean = __destructured__1_.tracked
    if (tracked) {
        salvo.std.runtime.release(actors, waiters, pools, target)
    }
    return Token(target = target, slot = slot, tracked = false)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun release(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, target: salvo.Union3<ToActor, ToWaiter, ToTask>) {
    if ((target is salvo.Union3.U1<*, *, *>)) {
        val to: ToActor = ((target as salvo.Union3.U1<*, *, *>).value as ToActor)
        var a: ActorRec = kotlin.run {
            val __pick22_: ActorRec? = salvo.std.core.list.getPlatform_(actors, to.addr)
            when {
                (__pick22_ != null) -> {
                    val __pick22__1_: ActorRec = __pick22_!!
                    __pick22__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1397:41")
                }
            }
        }
        if ((a.owed > 0)) {
            a.owed = (a.owed - 1)
        }
    } else if ((target is salvo.Union3.U2<*, *, *>)) {
        val tw: ToWaiter = ((target as salvo.Union3.U2<*, *, *>).value as ToWaiter)
        val pool: Int = kotlin.run {
            val __proj__3_: WaiterRec = kotlin.run {
                val __pick23_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, tw.wid)
                when {
                    (__pick23_ != null) -> {
                        val __pick23__2_: WaiterRec = __pick23_!!
                        __pick23__2_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1402:50")
                    }
                }
            }
            __proj__3_.pool
        }
        var p: PoolRec = kotlin.run {
            val __pick24_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick24_ != null) -> {
                    val __pick24__4_: PoolRec = __pick24_!!
                    __pick24__4_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1403:37")
                }
            }
        }
        if ((p.owed > 0)) {
            p.owed = (p.owed - 1)
        }
    } else {
        val target__5_: ToTask = ((target as salvo.Union3.U3<*, *, *>).value as ToTask)
        var p: PoolRec = kotlin.run {
            val __pick25_: PoolRec? = salvo.std.core.list.getPlatform_(pools, target__5_.pool)
            when {
                (__pick25_ != null) -> {
                    val __pick25__6_: PoolRec = __pick25_!!
                    __pick25__6_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1408:44")
                }
            }
        }
        if ((p.owed > 0)) {
            p.owed = (p.owed - 1)
        }
    }
}

fun reuseWaiter(waiters: salvo.platform.std.core.list.MutList<WaiterRec>, free: salvo.platform.std.core.list.MutList<Int>, pool: Int, slot: Long): Int {
    val __subject__1_: Int? = salvo.std.core.list.removeFirstPlatform_(free)
    if ((__subject__1_ != null)) {
        val wid: Int = __subject__1_!!
        var w: WaiterRec = kotlin.run {
            val __pick26_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, wid)
            when {
                (__pick26_ != null) -> {
                    val __pick26__2_: WaiterRec = __pick26_!!
                    __pick26__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1421:38")
                }
            }
        }
        w.pool = pool
        w.filled = false
        w.parker = null
        w.waiting = 0
        w.waitingActor = (-1)
        w.slot = slot
        return wid
    }
    salvo.std.core.list.addPlatform_(waiters, WaiterRec(pool = pool, value = salvo.std.runtime.slotEmptyPlatform_(), filled = false, parker = null, waiting = 0, waitingActor = (-1), slot = slot))
    return (salvo.std.core.list.sizePlatform_(waiters) - 1)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun deliverTo(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, t: Token, value: salvo.platform.std.runtime.Dyn) {
    val __destructured__1_: Token = t
    val target: salvo.Union3<ToActor, ToWaiter, ToTask> = __destructured__1_.target
    val slot: Long = __destructured__1_.slot
    val tracked: Boolean = __destructured__1_.tracked
    if (tracked) {
        salvo.std.runtime.release(actors, waiters, pools, target)
    }
    if ((target is salvo.Union3.U1<*, *, *>)) {
        val to: ToActor = ((target as salvo.Union3.U1<*, *, *>).value as ToActor)
        val a: ActorRec = kotlin.run {
            val __pick27_: ActorRec? = salvo.std.core.list.getPlatform_(actors, to.addr)
            when {
                (__pick27_ != null) -> {
                    val __pick27__2_: ActorRec = __pick27_!!
                    __pick27__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1456:41")
                }
            }
        }
        if (a.dead) {
            salvo.std.runtime.dropDynPlatform_(value)
            return
        }
        salvo.std.core.deque.addLastPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), slot)
        val e: salvo.Union3<Delivered, Answered, Reported> = salvo.Union3.U2<Delivered, Answered, Reported>(Answered(slot = slot, value = value))
        salvo.std.core.deque.addLastPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>), e)
        if (salvo.std.runtime.markReady(a, pools, to.addr)) {
            val pool: Int = a.pool
            salvo.std.runtime.wakePool(pools, pool)
        }
    } else if ((target is salvo.Union3.U2<*, *, *>)) {
        val tw: ToWaiter = ((target as salvo.Union3.U2<*, *, *>).value as ToWaiter)
        var w: WaiterRec = kotlin.run {
            val __pick28_: WaiterRec? = salvo.std.core.list.getPlatform_(waiters, tw.wid)
            when {
                (__pick28_ != null) -> {
                    val __pick28__3_: WaiterRec = __pick28_!!
                    __pick28__3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1469:41")
                }
            }
        }
        if (((w.slot != slot) || w.filled)) {
            salvo.std.runtime.dropDynPlatform_(value)
            return
        }
        salvo.std.runtime.slotPutPlatform_(w.value, value)
        w.filled = true
        if ((w.parker != null)) {
            val p: salvo.platform.std.runtime.Parker = w.parker!!
            salvo.std.runtime.unparkPlatform_(p)
        }
    } else {
        val target__4_: ToTask = ((target as salvo.Union3.U3<*, *, *>).value as ToTask)
        val __destructured__5_: ToTask = target__4_
        val pool: Int = __destructured__5_.pool
        val body: salvo.platform.std.runtime.Body = __destructured__5_.body
        val p: PoolRec = kotlin.run {
            val __pick29_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick29_ != null) -> {
                    val __pick29__6_: PoolRec = __pick29_!!
                    __pick29__6_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1481:37")
                }
            }
        }
        salvo.std.core.deque.addLastPlatform_((p.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>), TaskRun(body = body, value = value))
        salvo.std.runtime.wakePool(pools, pool)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun reportFault(actors: salvo.platform.std.core.list.MutList<ActorRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int, reason: String) {
    val sink: Int = kotlin.run {
        val __proj__2_: PoolRec = kotlin.run {
            val __pick30_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
            when {
                (__pick30_ != null) -> {
                    val __pick30__1_: PoolRec = __pick30_!!
                    __pick30__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1493:42")
                }
            }
        }
        __proj__2_.sink
    }
    if ((sink >= 0)) {
        val s: ActorRec = kotlin.run {
            val __pick31_: ActorRec? = salvo.std.core.list.getPlatform_(actors, sink)
            when {
                (__pick31_ != null) -> {
                    val __pick31__3_: ActorRec = __pick31_!!
                    __pick31__3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1495:38")
                }
            }
        }
        if (!(s.dead)) {
            val e: salvo.Union3<Delivered, Answered, Reported> = salvo.Union3.U3<Delivered, Answered, Reported>(Reported(reason = reason))
            salvo.std.core.deque.addLastPlatform_((s.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>), e)
            salvo.std.core.deque.addLastPlatform_((s.slots as salvo.platform.std.core.deque.MutDeque<Long>), ((-1)).toLong())
            if (salvo.std.runtime.markReady(s, pools, sink)) {
                val sinkPool: Int = s.pool
                salvo.std.runtime.wakePool(pools, sinkPool)
            }
            return
        }
    }
    __module_use0_0_.report("salvo: an uncaught fault on pool ${pool}: ${reason}")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun quiet(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, externals: Int): Boolean {
    if ((externals > 0)) {
        return false
    }
    for (p in salvo.platform.std.core.list.each(pools)) {
        if ((salvo.std.core.deque.sizePlatform_((p.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>)) > 0)) {
            return false
        }
    }
    for (a in salvo.platform.std.core.list.each(actors)) {
        if (((!(a.running) && !(a.dead)) && !((salvo.std.runtime.deliverable((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), a.gate) == null)))) {
            return false
        }
    }
    for (w in salvo.platform.std.core.list.each(waiters)) {
        if (((w.waiting > 0) && w.filled)) {
            return false
        }
    }
    return true
}

fun fireIdle(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, hooks: salvo.platform.std.core.list.MutList<IdleHook>) {
    while (true) {
        val __subject__1_: IdleHook? = salvo.std.core.list.removeFirstPlatform_(hooks)
        if (!((__subject__1_ != null))) {
            break
        }
        val h: IdleHook = __subject__1_!!
        val __destructured__2_: IdleHook = h
        val pool: Int = __destructured__2_.pool
        val token: Token = __destructured__2_.token
        var gates: Int = 0
        var tokens: Int = kotlin.run {
            val __proj__4_: PoolRec = kotlin.run {
                val __pick32_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
                when {
                    (__pick32_ != null) -> {
                        val __pick32__3_: PoolRec = __pick32_!!
                        __pick32__3_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime:1557:48")
                    }
                }
            }
            __proj__4_.owed
        }
        for (a in salvo.platform.std.core.list.each(actors)) {
            if ((a.pool == pool)) {
                tokens = (tokens + a.owed)
                if ((!((a.gate == null)) && !(a.dead))) {
                    gates = (gates + 1)
                }
            }
        }
        salvo.std.runtime.deliverTo(actors, waiters, pools, token, salvo.std.runtime.erasePlatform_(salvo.std.core.actor.Idle(parkedGates = gates, parkedTokens = tokens)))
    }
}

fun deadlockReport(actors: salvo.platform.std.core.list.MutList<ActorRec>, waiters: salvo.platform.std.core.list.MutList<WaiterRec>, own: Int): String {
    val occupied: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (w in salvo.platform.std.core.list.each(waiters)) {
        if (((w.waiting > 0) && (w.waitingActor >= 0))) {
            salvo.std.core.list.addPlatform_(occupied, "actor ${w.waitingActor}")
        }
    }
    val gated: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    var i: Int = 0
    for (a in salvo.platform.std.core.list.each(actors)) {
        if ((!((a.gate == null)) && !(a.dead))) {
            salvo.std.core.list.addPlatform_(gated, "actor ${i}")
        }
        i = (i + 1)
    }
    val who: String = (if ((own >= 0)) {
        "actor ${own}"
    } else {
        "main"
    })
    val clauses: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    if ((salvo.std.core.list.sizePlatform_(occupied) > 0)) {
        salvo.std.core.list.addPlatform_(clauses, "parked in a wait: ${salvo.std.core.string.joinPlatform_(occupied, ", ")}")
    }
    if ((salvo.std.core.list.sizePlatform_(gated) > 0)) {
        salvo.std.core.list.addPlatform_(clauses, "parked gates: ${salvo.std.core.string.joinPlatform_(gated, ", ")}")
    }
    val detail: String = (if ((salvo.std.core.list.sizePlatform_(clauses) == 0)) {
        ""
    } else {
        " (${salvo.std.core.string.joinPlatform_(clauses, "; ")})"
    })
    return "salvo: deadlock: nothing can run while ${who} waits${detail}"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun takeWork(actors: salvo.platform.std.core.list.MutList<ActorRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int, exclude: Int): salvo.Union2<RunActor, RunTask>? {
    val p: PoolRec = kotlin.run {
        val __pick33_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
        when {
            (__pick33_ != null) -> {
                val __pick33__1_: PoolRec = __pick33_!!
                __pick33__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.runtime:1616:33")
            }
        }
    }
    val task: TaskRun? = salvo.std.core.deque.removeFirstPlatform_((p.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>))
    if ((task != null)) {
        val t: TaskRun = task!!
        val __destructured__2_: TaskRun = t
        val body: salvo.platform.std.runtime.Body = __destructured__2_.body
        val value: salvo.platform.std.runtime.Dyn = __destructured__2_.value
        return salvo.Union2.U2<RunActor, RunTask>(RunTask(pool = pool, body = body, value = value))
    }
    while (true) {
        val __subject__3_: Int? = salvo.std.core.deque.removeFirstPlatform_((p.ready as salvo.platform.std.core.deque.MutDeque<Int>))
        if (!((__subject__3_ != null))) {
            break
        }
        val i: Int = __subject__3_!!
        var a: ActorRec = kotlin.run {
            val __pick34_: ActorRec? = salvo.std.core.list.getPlatform_(actors, i)
            when {
                (__pick34_ != null) -> {
                    val __pick34__4_: ActorRec = __pick34_!!
                    __pick34__4_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1623:35")
                }
            }
        }
        a.ready = false
        if ((((i != exclude) && !(a.running)) && !(a.dead))) {
            val at: Int? = salvo.std.runtime.deliverable((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), a.gate)
            if ((at != null)) {
                val k: Int = at!!
                val _slot: Long? = salvo.std.core.deque.removeAtPlatform_((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), k)
                val e: salvo.Union3<Delivered, Answered, Reported>? = salvo.std.core.deque.removeAtPlatform_((a.queue as salvo.platform.std.core.deque.MutDeque<salvo.Union3<Delivered, Answered, Reported>>), k)
                (if (!(!((e == null)))) throw AssertionError("salvo: assertion failed at std.runtime:1630:17") else Unit)
                a.running = true
                val body: salvo.platform.std.runtime.Body = kotlin.run {
                    val __pick35_: salvo.platform.std.runtime.Body? = salvo.std.runtime.slotTakePlatform_(a.body)
                    when {
                        (__pick35_ != null) -> {
                            val __pick35__5_: salvo.platform.std.runtime.Body = __pick35_!!
                            __pick35__5_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.runtime:1632:49")
                        }
                    }
                }
                val e__6_: salvo.Union3<Delivered, Answered, Reported> = e!!
                return salvo.std.runtime.workOf(a, i, e__6_, body)
            }
        }
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun markReady(a: ActorRec, pools: salvo.platform.std.core.list.MutList<PoolRec>, addr: Int): Boolean {
    if (((a.ready || a.running) || a.dead)) {
        return false
    }
    if ((salvo.std.runtime.deliverable((a.slots as salvo.platform.std.core.deque.MutDeque<Long>), a.gate) == null)) {
        return false
    }
    a.ready = true
    val p: PoolRec = kotlin.run {
        val __pick36_: PoolRec? = salvo.std.core.list.getPlatform_(pools, a.pool)
        when {
            (__pick36_ != null) -> {
                val __pick36__1_: PoolRec = __pick36_!!
                __pick36__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.runtime:1651:41")
            }
        }
    }
    salvo.std.core.deque.addLastPlatform_((p.ready as salvo.platform.std.core.deque.MutDeque<Int>), addr)
    return true
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun workOf(a: ActorRec, addr: Int, e: salvo.Union3<Delivered, Answered, Reported>, body: salvo.platform.std.runtime.Body): salvo.Union2<RunActor, RunTask>? {
    if ((e is salvo.Union3.U1<*, *, *>)) {
        val d: Delivered = ((e as salvo.Union3.U1<*, *, *>).value as Delivered)
        a.userLen = (a.userLen - 1)
        val woken: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeFirstPlatform_((a.blocked as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>))
        if ((woken != null)) {
            val b: salvo.platform.std.runtime.Parker = woken!!
            salvo.std.runtime.unparkPlatform_(b)
        }
        val __destructured__1_: Delivered = d
        val msg: salvo.platform.std.runtime.Dyn = __destructured__1_.msg
        val from: Long = __destructured__1_.from
        if ((from >= 0L)) {
            salvo.std.runtime.grantedPlatform_(addr, a.pool, from)
        }
        return salvo.Union2.U1<RunActor, RunTask>(RunActor(addr = addr, pool = a.pool, kind = 0, slot = 0L, value = msg, body = body))
    }
    if ((e is salvo.Union3.U3<*, *, *>)) {
        val r: Reported = ((e as salvo.Union3.U3<*, *, *>).value as Reported)
        return salvo.Union2.U1<RunActor, RunTask>(RunActor(addr = addr, pool = a.pool, kind = 2, slot = 0L, value = salvo.std.runtime.erasePlatform_(r.reason), body = body))
    }
    val e__2_: Answered = ((e as salvo.Union3.U2<*, *, *>).value as Answered)
    val __destructured__3_: Answered = e__2_
    val slot: Long = __destructured__3_.slot
    val value: salvo.platform.std.runtime.Dyn = __destructured__3_.value
    var opens: Boolean = false
    if ((a.gate != null)) {
        val g: Long = a.gate!!
        opens = (g == slot)
    }
    if (opens) {
        a.gate = null
    }
    return salvo.Union2.U1<RunActor, RunTask>(RunActor(addr = addr, pool = a.pool, kind = 1, slot = slot, value = value, body = body))
}

fun deliverable(slots: kotlin.collections.ArrayDeque<Long>, gate: Long?): Int? {
    if ((salvo.std.core.deque.sizePlatform_(slots) == 0)) {
        return null
    }
    if ((gate == null)) {
        return 0
    }
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.deque.sizePlatform_(slots)))) {
            break
        }
        val gate__2_: Long = gate!!
        if ((kotlin.run {
            val __pick37_: Long? = salvo.std.core.deque.getPlatform_(slots, i)
            when {
                (__pick37_ != null) -> {
                    val __pick37__1_: Long = __pick37_!!
                    __pick37__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime:1699:30")
                }
            }
        } == gate__2_)) {
            return i
        }
        i = (i + 1)
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun wakePool(pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int) {
    val p: PoolRec = kotlin.run {
        val __pick38_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
        when {
            (__pick38_ != null) -> {
                val __pick38__1_: PoolRec = __pick38_!!
                __pick38__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.runtime:1713:33")
            }
        }
    }
    val __subject__2_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeFirstPlatform_((p.idle as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>))
    if ((__subject__2_ != null)) {
        val w: salvo.platform.std.runtime.Parker = __subject__2_!!
        salvo.std.runtime.unparkPlatform_(w)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun wakeEvery(pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int) {
    val p: PoolRec = kotlin.run {
        val __pick39_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
        when {
            (__pick39_ != null) -> {
                val __pick39__1_: PoolRec = __pick39_!!
                __pick39__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.runtime:1721:33")
            }
        }
    }
    while (true) {
        val __subject__2_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeFirstPlatform_((p.idle as salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>))
        if (!((__subject__2_ != null))) {
            break
        }
        val w: salvo.platform.std.runtime.Parker = __subject__2_!!
        salvo.std.runtime.unparkPlatform_(w)
    }
}

fun wakeWaiters(waiters: salvo.platform.std.core.list.MutList<WaiterRec>) {
    for (w in salvo.platform.std.core.list.each(waiters)) {
        if (((w.waiting > 0) && (w.parker != null))) {
            val p: salvo.platform.std.runtime.Parker = w.parker!!
            salvo.std.runtime.unparkPlatform_(p)
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun retireIfDone(actors: salvo.platform.std.core.list.MutList<ActorRec>, pools: salvo.platform.std.core.list.MutList<PoolRec>, pool: Int) {
    var p: PoolRec = kotlin.run {
        val __pick40_: PoolRec? = salvo.std.core.list.getPlatform_(pools, pool)
        when {
            (__pick40_ != null) -> {
                val __pick40__1_: PoolRec = __pick40_!!
                __pick40__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.runtime:1745:33")
            }
        }
    }
    if ((((!(p.dedicated) || p.retired) || (salvo.std.core.deque.sizePlatform_((p.tasks as salvo.platform.std.core.deque.MutDeque<TaskRun>)) > 0)) || (p.owed > 0))) {
        return
    }
    for (a in salvo.platform.std.core.list.each(actors)) {
        if (((a.pool == pool) && !(a.dead))) {
            return
        }
    }
    p.retired = true
    salvo.std.runtime.wakeEvery(pools, pool)
}

fun wakeAllPools(pools: salvo.platform.std.core.list.MutList<PoolRec>) {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(pools)))) {
            break
        }
        salvo.std.runtime.wakeEvery(pools, i)
        i = (i + 1)
    }
}

fun newPoolOf(n: Int, sink: Int): Int {
    return salvo.std.runtime.startPool(n, sink, false)
}

fun newDedicatedPool(): Int {
    return salvo.std.runtime.startPool(1, (-1), true)
}

fun waiterRecordCount(): Int {
    return __module_use1_0_.waiterRecords()
}

fun retiredWorkerCount(): Int {
    return __module_use1_0_.retiredWorkers()
}

fun startPool(n: Int, sink: Int, dedicated: Boolean): Int {
    val id: Int = __module_use1_0_.newPool(sink, dedicated)
    if (__module_use1_0_.isVirtual()) {
        return id
    }
    var i: Int = 0
    while (true) {
        if (!((i < n))) {
            break
        }
        salvo.std.runtime.startThreadPlatform_(fun() {
            salvo.std.runtime.servePool(id)
        })
        i = (i + 1)
    }
    return id
}

fun spawnBody(pool: Int, bound: Int, body: salvo.platform.std.runtime.Body): Int {
    return __module_use1_0_.newActor(pool, bound, body)
}

fun sendDyn(addr: Int, msg: salvo.platform.std.runtime.Dyn) {
    val back: salvo.platform.std.runtime.Dyn? = salvo.std.runtime.sendOrBack(addr, msg)
    if ((back != null)) {
        val d: salvo.platform.std.runtime.Dyn = back!!
        salvo.std.runtime.dropDynPlatform_(d)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun sendOrBack(addr: Int, msg: salvo.platform.std.runtime.Dyn): salvo.platform.std.runtime.Dyn? {
    var r: salvo.Union4<Sent, Dead, Full, Remote> = __module_use1_0_.enqueue(addr, msg, salvo.std.runtime.thisParkerPlatform_())
    while (true) {
        if (!((r is salvo.Union4.U3<*, *, *, *>))) {
            break
        }
        val full: Full = ((r as salvo.Union4.U3<*, *, *, *>).value as Full)
        if (__module_use1_0_.isVirtual()) {
            salvo.std.runtime.makeRoom(addr)
            val __destructured__1_: Full = full
            val again: salvo.platform.std.runtime.Dyn = __destructured__1_.msg
            r = __module_use1_0_.enqueue(addr, again, salvo.std.runtime.thisParkerPlatform_())
            continue
        }
        if ((((salvo.std.runtime.herePoolPlatform_() == salvo.std.runtime.mainPool()) && (salvo.std.runtime.hereActorPlatform_() == salvo.std.runtime.noFrame())) && (__module_use1_0_.poolOfActor(addr) == salvo.std.runtime.mainPool()))) {
            __module_use0_0_.report("salvo: deadlock: the main pool's actor ${addr} has a full mailbox and the only thread that could drain it is the one sending: the main pool has one worker, `main` itself, and it serves work only inside a `waitfor` — send fewer messages before waiting, raise the handler's `mailbox` capacity, or place the actor on a pool of its own")
            salvo.std.runtime.exitProcessPlatform_(1)
        }
        salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
        val __destructured__2_: Full = full
        val back: salvo.platform.std.runtime.Dyn = __destructured__2_.msg
        r = __module_use1_0_.enqueue(addr, back, salvo.std.runtime.thisParkerPlatform_())
    }
    if ((r is salvo.Union4.U3<*, *, *, *>)) {
        val full: Full = ((r as salvo.Union4.U3<*, *, *, *>).value as Full)
        salvo.std.runtime.dropFull(full)
        return null
    }
    if ((r is salvo.Union4.U4<*, *, *, *>)) {
        val remote: Remote = ((r as salvo.Union4.U4<*, *, *, *>).value as Remote)
        val __destructured__3_: Remote = remote
        val back: salvo.platform.std.runtime.Dyn = __destructured__3_.msg
        return back
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun makeRoom(addr: Int) {
    val w: salvo.Union2<RunActor, RunTask>? = __module_use1_0_.virtualWork(salvo.std.runtime.hereActorPlatform_())
    if ((w is salvo.Union2.U1<*, *>)) {
        val ra: RunActor = ((w as salvo.Union2.U1<*, *>).value as RunActor)
        salvo.std.runtime.runActor(ra)
        return
    }
    if ((w is salvo.Union2.U2<*, *>)) {
        val rt: RunTask = ((w as salvo.Union2.U2<*, *>).value as RunTask)
        salvo.std.runtime.runTask(rt)
        return
    }
    __module_use0_0_.report("salvo: deadlock: actor ${addr} has a full mailbox and nothing can run to drain it: an actor test runs every pool on one thread")
    salvo.std.runtime.exitProcessPlatform_(1)
}

fun markProxy(addr: Int) {
    __module_use1_0_.setProxy(addr)
}

fun mint(addr: Int, gated: Boolean): Token {
    return __module_use1_0_.mintActor(addr, gated)
}

fun mintTaskOn(pool: Int, body: salvo.platform.std.runtime.Body): Token {
    return __module_use1_0_.mintTask(pool, body)
}

fun waiter(): WaiterMint {
    return __module_use1_0_.mintWaiter(salvo.std.runtime.herePoolPlatform_())
}

fun answer(t: Token, value: salvo.platform.std.runtime.Dyn) {
    __module_use1_0_.deliver(t, value)
}

fun watch(addr: Int, t: Token) {
    __module_use1_0_.watchActor(addr, t)
}

fun onIdle(pool: Int, t: Token) {
    __module_use1_0_.idleHook(pool, t)
}

fun externalBegin() {
    if (__module_use1_0_.isVirtual()) {
        __module_use0_0_.report("salvo: an actor test opened a host thread (a platform handler that reads or listens on a thread of its own): the virtual runtime runs everything on one thread, so its work would not be deterministic — use an in-memory fake (`MemTransport`, `MemFs`)")
        salvo.std.runtime.exitProcessPlatform_(1)
    }
    __module_use1_0_.external(1)
}

fun enterVirtual(seed: Long) {
    __module_use1_0_.goVirtual(seed)
}

fun randomDouble(): Double {
    return __module_use1_0_.randomUnit()
}

fun virtualRuntime(): Boolean {
    return __module_use1_0_.isVirtual()
}

fun setVirtualNow(at: Long) {
    __module_use1_0_.advanceTo(at)
}

fun onClock(t: Token) {
    __module_use1_0_.clockHook(t)
}

fun externalEnd() {
    __module_use1_0_.external((-1))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun awaitAnswer(wid: Int): salvo.platform.std.runtime.Dyn {
    val pool: Int = salvo.std.runtime.herePoolPlatform_()
    val own: Int = salvo.std.runtime.hereActorPlatform_()
    val frame: Int = (if ((own == salvo.std.runtime.noFrame())) {
        2
    } else {
        1
    })
    while (true) {
        val step: salvo.Union6<Got, RunActor, RunTask, Sleep, Again, Stuck> = __module_use1_0_.waitStep(wid, pool, own, frame, salvo.std.runtime.thisParkerPlatform_())
        if ((step is salvo.Union6.U1<*, *, *, *, *, *>)) {
            val g: Got = ((step as salvo.Union6.U1<*, *, *, *, *, *>).value as Got)
            val __destructured__1_: Got = g
            val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
            return value
        }
        if ((step is salvo.Union6.U2<*, *, *, *, *, *>)) {
            val ra: RunActor = ((step as salvo.Union6.U2<*, *, *, *, *, *>).value as RunActor)
            salvo.std.runtime.runActor(ra)
        } else if ((step is salvo.Union6.U3<*, *, *, *, *, *>)) {
            val rt: RunTask = ((step as salvo.Union6.U3<*, *, *, *, *, *>).value as RunTask)
            salvo.std.runtime.runTask(rt)
        } else if ((step is salvo.Union6.U6<*, *, *, *, *, *>)) {
            val s: Stuck = ((step as salvo.Union6.U6<*, *, *, *, *, *>).value as Stuck)
            __module_use0_0_.report(s.report)
            salvo.std.runtime.exitProcessPlatform_(1)
        } else if ((step is salvo.Union6.U4<*, *, *, *, *, *>)) {
            val step__2_: Sleep = ((step as salvo.Union6.U4<*, *, *, *, *, *>).value as Sleep)
            salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
        }
    }
    throw AssertionError("salvo: unreachable at std.runtime:2051:5")
    return salvo.std.runtime.unerasePlatform_(salvo.std.runtime.erasePlatform_(0))
}

fun runActor(ra: RunActor) {
    salvo.std.runtime.flushFramesPlatform_()
    val __destructured__1_: RunActor = ra
    val addr: Int = __destructured__1_.addr
    val pool: Int = __destructured__1_.pool
    val kind: Int = __destructured__1_.kind
    val slot: Long = __destructured__1_.slot
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    val savedPool: Int = salvo.std.runtime.herePoolPlatform_()
    val savedActor: Int = salvo.std.runtime.hereActorPlatform_()
    salvo.std.runtime.setHerePlatform_(pool, addr)
    val ran: Ran = salvo.std.runtime.activatePlatform_(body, kind, slot, value)
    salvo.std.runtime.setHerePlatform_(savedPool, savedActor)
    val __destructured__2_: Ran = ran
    val back: salvo.platform.std.runtime.Body = __destructured__2_.body
    val fault: String? = __destructured__2_.fault
    __module_use1_0_.finish(addr, back, fault)
}

fun runTask(rt: RunTask) {
    val __destructured__1_: RunTask = rt
    val pool: Int = __destructured__1_.pool
    val body: salvo.platform.std.runtime.Body = __destructured__1_.body
    val value: salvo.platform.std.runtime.Dyn = __destructured__1_.value
    val savedPool: Int = salvo.std.runtime.herePoolPlatform_()
    val savedActor: Int = salvo.std.runtime.hereActorPlatform_()
    salvo.std.runtime.setHerePlatform_(pool, salvo.std.runtime.taskFrame())
    val ran: Ran = salvo.std.runtime.activatePlatform_(body, 1, 0L, value)
    salvo.std.runtime.setHerePlatform_(savedPool, savedActor)
    val __destructured__2_: Ran = ran
    val done: salvo.platform.std.runtime.Body = __destructured__2_.body
    val fault: String? = __destructured__2_.fault
    salvo.std.runtime.dropBodyPlatform_(done)
    __module_use1_0_.taskDone(pool, fault)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun servePool(pool: Int) {
    salvo.std.runtime.setHerePlatform_(pool, salvo.std.runtime.noFrame())
    while (true) {
        val w: salvo.Union3<RunActor, RunTask, Retire>? = __module_use1_0_.nextWork(pool, salvo.std.runtime.thisParkerPlatform_())
        if ((w is salvo.Union3.U1<*, *, *>)) {
            val ra: RunActor = ((w as salvo.Union3.U1<*, *, *>).value as RunActor)
            salvo.std.runtime.runActor(ra)
        } else if ((w is salvo.Union3.U2<*, *, *>)) {
            val rt: RunTask = ((w as salvo.Union3.U2<*, *, *>).value as RunTask)
            salvo.std.runtime.runTask(rt)
        } else if ((w is salvo.Union3.U3<*, *, *>)) {
            val w__1_: Retire = ((w as salvo.Union3.U3<*, *, *>).value as Retire)
            return
        } else {
            salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
        }
    }
    throw AssertionError("salvo: unreachable at std.runtime:2099:5")
}

fun tokenToActor(addr: Int, slot: Long): Token {
    return Token(target = salvo.Union3.U1<ToActor, ToWaiter, ToTask>(ToActor(addr = addr)), slot = slot, tracked = false)
}

fun tokenToWaiter(wid: Int, slot: Long): Token {
    return Token(target = salvo.Union3.U2<ToActor, ToWaiter, ToTask>(ToWaiter(wid = wid)), slot = slot, tracked = false)
}

data class Exported(
    val kind: Int,
    val id: Int,
    val slot: Long,
    val body: salvo.platform.std.runtime.Body?,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun exportToken(t: Token): Exported {
    val __destructured__1_: Token = t
    val target: salvo.Union3<ToActor, ToWaiter, ToTask> = __destructured__1_.target
    val slot: Long = __destructured__1_.slot
    val tracked: Boolean = __destructured__1_.tracked
    if ((target is salvo.Union3.U3<*, *, *>)) {
        val tt: ToTask = ((target as salvo.Union3.U3<*, *, *>).value as ToTask)
        val __destructured__2_: ToTask = tt
        val pool: Int = __destructured__2_.pool
        val body: salvo.platform.std.runtime.Body = __destructured__2_.body
        return Exported(kind = 2, id = pool, slot = slot, body = body)
    }
    var kind: Int = 0
    var id: Int = 0
    if ((target is salvo.Union3.U1<*, *, *>)) {
        val to: ToActor = ((target as salvo.Union3.U1<*, *, *>).value as ToActor)
        id = to.addr
    } else if ((target is salvo.Union3.U2<*, *, *>)) {
        val tw: ToWaiter = ((target as salvo.Union3.U2<*, *, *>).value as ToWaiter)
        kind = 1
        id = tw.wid
    }
    return Exported(kind = kind, id = id, slot = slot, body = null)
}

fun dropExported(e: Exported) {
    val __destructured__1_: Exported = e
    val kind: Int = __destructured__1_.kind
    val id: Int = __destructured__1_.id
    val slot: Long = __destructured__1_.slot
    val body: salvo.platform.std.runtime.Body? = __destructured__1_.body
    if ((body != null)) {
        val b: salvo.platform.std.runtime.Body = body!!
        salvo.std.runtime.dropBodyPlatform_(b)
    }
}

fun deliverRemote(addr: Int, msg: salvo.platform.std.runtime.Dyn, from: Long): Boolean {
    return __module_use1_0_.enqueueRemote(addr, msg, from)
}

fun killActor(addr: Int, reason: String) {
    __module_use1_0_.kill(addr, reason)
}

fun mailboxRoom(addr: Int): Int {
    return __module_use1_0_.room(addr)
}

fun mailboxQueued(addr: Int): Int {
    return __module_use1_0_.queued(addr)
}

fun currentPool(): Int {
    return salvo.std.runtime.herePoolPlatform_()
}

fun mailboxDead(addr: Int): Boolean {
    return __module_use1_0_.isDead(addr)
}

fun identityBits(): Long {
    return salvo.std.runtime.freshBits()
}

fun actorPool(addr: Int): Int {
    return __module_use1_0_.poolOfActor(addr)
}

fun waiterPool(wid: Int): Int {
    return __module_use1_0_.poolOfWaiter(wid)
}

fun spawnInert(): Int {
    return salvo.std.runtime.spawnBody(0, 0, salvo.std.runtime.bodyOfPlatform_(fun(kind: Int, slot: Long, value: salvo.platform.std.runtime.Dyn) {
        return salvo.std.runtime.dropDynPlatform_(value)
    }))
}

