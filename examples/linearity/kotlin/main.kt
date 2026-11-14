package salvo.main

import salvo.*

data class Ticket(
    val id: Int,
    val seat: String,
)

object __Codec_Ticket_ : salvo.WireCodec<Ticket> {
    override fun enc(v: Ticket, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.id, out)
        salvo.StrCodec.enc(v.seat, out)
    }
    override fun dec(inp: salvo.WireIn): Ticket = Ticket(salvo.IntCodec.dec(inp), salvo.StrCodec.dec(inp))
}

fun issue(console_: salvo.std.core.console.Console, id: Int, seat: String): Ticket {
    salvo.std.core.console.println__Str_(console_, "1. issued #${id} for ${seat}")
    return Ticket(id = id, seat = seat)
}

fun redeem(console_: salvo.std.core.console.Console, ticket: Ticket) {
    salvo.std.core.console.println__Str_(console_, "1. redeemed #${ticket.id}")
}

fun oneUse(console_: salvo.std.core.console.Console) {
    val ticket: Ticket = salvo.main.issue(console_, 1, "12A")
    salvo.main.redeem(console_, ticket)
    salvo.std.core.console.println__Str_(console_, "2. gone after one use")
}

fun describe(console_: salvo.std.core.console.Console, ticket: Ticket) {
    salvo.std.core.console.println__Str_(console_, "3. still holding #${ticket.id} (${ticket.seat})")
}

fun borrowThenUse(console_: salvo.std.core.console.Console) {
    val ticket: Ticket = salvo.main.issue(console_, 2, "3C")
    salvo.main.describe(console_, ticket)
    salvo.main.describe(console_, ticket)
    salvo.main.redeem(console_, ticket)
}

fun readAField(console_: salvo.std.core.console.Console) {
    val ticket: Ticket = salvo.main.issue(console_, 3, "1A")
    val seat: String = ticket.seat
    salvo.std.core.console.println__Str_(console_, "4. read ${seat}, and #${ticket.id} is still owed")
    salvo.main.redeem(console_, ticket)
}

fun<T> handOver(console_: salvo.std.core.console.Console, value: T, to: (salvo.std.core.console.Console, T) -> Unit) {
    to(console_, value)
}

fun genericHandoff(console_: salvo.std.core.console.Console) {
    val ticket: Ticket = salvo.main.issue(console_, 4, "9B")
    salvo.main.handOver(console_, ticket, fun(__leff0_: salvo.std.core.console.Console, t: Ticket) {
        return salvo.main.redeem(__leff0_, t)
    })
}

fun scrap(ticket: Ticket) {
}

fun aQueueOfTickets(console_: salvo.std.core.console.Console) {
    val queue: salvo.platform.std.core.deque.MutDeque<Ticket> = salvo.std.core.deque.mutDequeOf()
    salvo.std.core.deque.addLastPlatform_(queue, salvo.main.issue(console_, 5, "2B"))
    salvo.std.core.deque.addLastPlatform_(queue, salvo.main.issue(console_, 6, "2C"))
    salvo.std.core.console.println__Str_(console_, "6. queued ${salvo.std.core.deque.sizePlatform_(queue)}")
    val first: Ticket? = salvo.std.core.deque.removeFirstPlatform_(queue)
    when {
        (first != null) -> {
            val first__1_: Ticket = first!!
            salvo.main.redeem(console_, first__1_)
        }
        (first == null) -> {
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:133:5"))
        }
    }
    while (true) {
        val __subject__2_: Ticket? = salvo.std.core.deque.removeFirstPlatform_(queue)
        if (!((__subject__2_ != null))) {
            break
        }
        val next: Ticket = __subject__2_!!
        salvo.main.redeem(console_, next)
    }
    salvo.std.core.deque.drain(Unit, queue, fun(__fx0_: Unit, __a0_: Ticket) {
        return salvo.main.scrap(__a0_)
    })
    salvo.std.core.console.println__Str_(console_, "6. queue drained")
}

fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    salvo.main.oneUse(__handle__2_)
    salvo.main.borrowThenUse(__handle__2_)
    salvo.main.readAField(__handle__2_)
    salvo.main.genericHandoff(__handle__2_)
    salvo.main.aQueueOfTickets(__handle__2_)
}

