package salvo.main

fun describeContainer(console_: salvo.std.core.console.Console, xs: List<Int>) {
    var sum: Int = 0
    for (n in salvo.platform.std.core.list.each(xs)) {
        sum = (sum + n)
    }
    salvo.std.core.console.println__Str_(console_, "1. list of ${salvo.std.core.list.sizePlatform_(xs)} sums to ${sum}")
    val letters: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>())
    for (c in salvo.platform.std.core.string.each("salvo")) {
        salvo.std.core.string.appendPlatform_(letters, "${c}.")
    }
    salvo.std.core.console.println__Str_(console_, "1. string: ${letters.toString()}")
    val arr: MutableList<Int> = mutableListOf<Int>(10, 20, 30)
    var fromArray: Int = 0
    for (n in arr) {
        fromArray = (fromArray + n)
    }
    salvo.std.core.console.println__Str_(console_, "1. array sums to ${fromArray}")
}

data class Countdown(
    var at: Int,
)

object __Codec_Countdown_ : salvo.WireCodec<Countdown> {
    override fun enc(v: Countdown, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): Countdown = Countdown(salvo.IntCodec.dec(inp))
}

fun countdown(from: Int): Countdown {
    return Countdown(at = from)
}

fun next__Countdown_(p: Countdown): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    if ((p.at <= 0)) {
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val now: Int = p.at
    p.at = (p.at - 1)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(now))
}

fun skip(p: Countdown): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    if ((p.at <= 1)) {
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val now: Int = p.at
    p.at = (p.at - 2)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(now))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun take(console_: salvo.std.core.console.Console, p: Countdown, count: Int) {
    var seen: Int = 0
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.next__Countdown_(p)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__3_
                salvo.std.core.console.println__Str_(console_, "2. got ${n}")
                seen = (seen + 1)
                if ((seen == count)) {
                    break
                }
            }
            else -> {
                break
            }
        }
    }
}

data class Halving(
    var start: Int,
    var at: Int,
)

object __Codec_Halving_ : salvo.WireCodec<Halving> {
    override fun enc(v: Halving, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.start, out)
        salvo.IntCodec.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): Halving = Halving(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun halving(start: Int): Halving {
    return Halving(start = start, at = start)
}

fun next__Halving_(__p_: Halving): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    if ((__p_.at <= 0)) {
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val now: Int = __p_.at
    __p_.at = (__p_.at / 2)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(now))
}

fun halvingFromTen(): Halving {
    return salvo.main.halving(10)
}

data class Bag(
    val items: List<Int>,
)

object __Codec_Bag_ : salvo.WireCodec<Bag> {
    override fun enc(v: Bag, out: salvo.WireOut) {
        salvo.ListCodec(salvo.IntCodec).enc(v.items, out)
    }
    override fun dec(inp: salvo.WireIn): Bag = Bag(salvo.ListCodec(salvo.IntCodec).dec(inp))
}

data class BagIter(
    var bag: Bag,
    var at: Int,
)

fun iter(bag: Bag): BagIter {
    return BagIter(bag = bag, at = 0)
}

fun next__BagIter_(__p_: BagIter): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    val e: Int? = salvo.std.core.list.getPlatform_(__p_.bag.items, __p_.at)
    if ((e == null)) {
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    __p_.at = (__p_.at + 1)
    val e__1_: Int = e!!
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(e__1_))
}

data class Fibs(
    var count: Int,
    var a: Int,
    var b: Int,
    var made: Int,
)

object __Codec_Fibs_ : salvo.WireCodec<Fibs> {
    override fun enc(v: Fibs, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.count, out)
        salvo.IntCodec.enc(v.a, out)
        salvo.IntCodec.enc(v.b, out)
        salvo.IntCodec.enc(v.made, out)
    }
    override fun dec(inp: salvo.WireIn): Fibs = Fibs(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun fibs(count: Int): Fibs {
    return Fibs(count = count, a = 0, b = 1, made = 0)
}

fun next__Fibs_(console_: salvo.std.core.console.Console, __p_: Fibs): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    if ((__p_.made >= __p_.count)) {
        salvo.std.core.console.println__Str_(console_, "3. finished")
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val now: Int = __p_.a
    val sum: Int = (__p_.a + __p_.b)
    __p_.a = __p_.b
    __p_.b = sum
    __p_.made = (__p_.made + 1)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(now))
}

data class Naturals(
    var from: Int,
    var at: Int,
)

object __Codec_Naturals_ : salvo.WireCodec<Naturals> {
    override fun enc(v: Naturals, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.from, out)
        salvo.IntCodec.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): Naturals = Naturals(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun naturals(from: Int): Naturals {
    return Naturals(from = from, at = from)
}

fun next__Naturals_(__p_: Naturals): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    val now: Int = __p_.at
    __p_.at = (__p_.at + 1)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(now))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It> sumOf(it: It, next: (It) -> salvo.Union2<Int, salvo.std.core.iterator.Finished>): Int {
    var total: Int = 0
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = next(it)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__3_
                total = (total + n)
            }
            else -> {
                break
            }
        }
    }
    return total
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<C, It> total(c: C, iter: (C) -> It, next: (It) -> salvo.Union2<Int, salvo.std.core.iterator.Finished>): Int {
    var total: Int = 0
    val __pass__1_: It = iter(c)
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__3_
                total = (total + n)
            }
            else -> {
                break
            }
        }
    }
    return total
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It> first(it: It, next: (It) -> salvo.Union2<Int, salvo.std.core.iterator.Finished>): Int {
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = next(it)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__3_
                return n
            }
            else -> {
                break
            }
        }
    }
    return (-1)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val xs: List<Int> = salvo.std.core.list.List__T_TArray_(1, mutableListOf<Int>(2, 3, 4))
    salvo.main.describeContainer(__handle__2_, xs)
    val p: Countdown = salvo.main.countdown(5)
    salvo.main.take(__handle__2_, p, 2)
    salvo.std.core.console.println__Str_(__handle__2_, "2. rest sums to ${salvo.main.sumOf(p, ::next__Countdown_)}")
    val q: Countdown = salvo.main.countdown(6)
    while (true) {
        val __step__4_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.skip(q)
        when {
            (__step__4_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__5_: Int = ((__step__4_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__5_
                salvo.std.core.console.println__Str_(__handle__2_, "2. skip ${n}")
            }
            else -> {
                break
            }
        }
    }
    val __pass__6_: Halving = salvo.main.halving(20)
    while (true) {
        val __step__7_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.next__Halving_(__pass__6_)
        when {
            (__step__7_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__8_: Int = ((__step__7_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__8_
                salvo.std.core.console.println__Str_(__handle__2_, "2b. halving ${n}")
            }
            else -> {
                break
            }
        }
    }
    val hp: Halving = salvo.main.halving(20)
    salvo.std.core.console.println__Str_(__handle__2_, "2b. summed from a held iterator: ${salvo.main.sumOf(hp, ::next__Halving_)}")
    salvo.std.core.console.println__Str_(__handle__2_, "2b. first from a fn returning one: ${salvo.main.first(salvo.main.halvingFromTen(), ::next__Halving_)}")
    val bag: Bag = Bag(items = salvo.std.core.list.List__T_TArray_(7, mutableListOf<Int>(8)))
    val __pass__9_: BagIter = salvo.main.iter(bag)
    while (true) {
        val __step__10_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.next__BagIter_(__pass__9_)
        when {
            (__step__10_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__11_: Int = ((__step__10_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__11_
                salvo.std.core.console.println__Str_(__handle__2_, "2c. bag ${n}")
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.console.println__Str_(__handle__2_, "2c. total of a bag ${salvo.main.total(bag, ::iter, ::next__BagIter_)}, of a list ${salvo.main.total(xs, { __a0_ -> salvo.std.core.list.iter(__a0_) }, { __a0_ -> salvo.std.core.list.next__ListIter_(__a0_) })}")
    val __pass__12_: Fibs = salvo.main.fibs(6)
    while (true) {
        val __step__13_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.next__Fibs_(__handle__2_, __pass__12_)
        when {
            (__step__13_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__14_: Int = ((__step__13_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__14_
                salvo.std.core.console.println__Str_(__handle__2_, "3. fib ${n}")
            }
            else -> {
                break
            }
        }
    }
    val __pass__15_: Naturals = salvo.main.naturals(10)
    while (true) {
        val __step__16_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.main.next__Naturals_(__pass__15_)
        when {
            (__step__16_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__17_: Int = ((__step__16_ as salvo.Union2.U1<*, *>).value as Int)
                val n: Int = __emitted__17_
                if ((n > 12)) {
                    break
                }
                salvo.std.core.console.println__Str_(__handle__2_, "3. natural ${n}")
            }
            else -> {
                break
            }
        }
    }
    val doubled: salvo.platform.std.core.list.MutList<Int> = salvo.std.core.seq.map__List_Fn_(Unit, xs, fun(__leff0_: Unit, n: Int): Int {
        return (n * 2)
    })
    val odd: salvo.platform.std.core.list.MutList<Int> = salvo.std.core.seq.filter__List_Fn_(Unit, xs, fun(__leff0_: Unit, n: Int): Boolean {
        return ((n % 2) == 1)
    })
    val total: Int = salvo.std.core.seq.reduce__List_A_Fn_(Unit, xs, 0, fun(__leff0_: Unit, acc: Int, n: Int): Int {
        return (acc + n)
    })
    salvo.std.core.console.println__Str_(__handle__2_, "5. list: ${salvo.std.core.list.sizePlatform_(doubled)} doubled, ${salvo.std.core.list.sizePlatform_(odd)} odd, total ${total}")
    val words: List<String> = salvo.std.core.list.List__T_TArray_("ann", mutableListOf<String>("bo", "carol"))
    val lengths: salvo.platform.std.core.list.MutList<Int> = salvo.std.core.seq.map__It_Fn_(Unit, salvo.std.core.list.iter(words), fun(__leff0_: Unit, w: String): Int {
        return salvo.std.core.string.sizePlatform_(w)
    }, fun(__fx0_: Unit, __a0_: salvo.std.core.list.ListIter<String>): salvo.Union2<String, salvo.std.core.iterator.Finished> {
        return salvo.std.core.list.next__ListIter_(__a0_)
    })
    salvo.std.core.console.println__Str_(__handle__2_, "5. lengths: ${salvo.std.core.seq.reduce__It_A_Fn_(Unit, salvo.std.core.list.iter(lengths), 0, fun(__leff0_: Unit, acc: Int, n: Int): Int {
        return (acc + n)
    }, fun(__fx0_: Unit, __a0_: salvo.std.core.list.ListIter<Int>): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
        return salvo.std.core.list.next__ListIter_(__a0_)
    })}")
    val word: String = "iteration"
    val vowels: salvo.platform.std.core.list.MutList<Char> = salvo.std.core.seq.filter__It_Fn_(Unit, salvo.std.core.string.iter(word), fun(__leff0_: Unit, c: Char): Boolean {
        return ((c == 'i') || (c == 'o'))
    }, fun(__fx0_: Unit, __a0_: salvo.std.core.string.StrIter): salvo.Union2<Char, salvo.std.core.iterator.Finished> {
        return salvo.std.core.string.next(__a0_)
    })
    salvo.std.core.console.println__Str_(__handle__2_, "5. vowels: ${salvo.std.core.list.sizePlatform_(vowels)}")
    salvo.std.core.console.println__Str_(__handle__2_, "5. halving total ${salvo.std.core.seq.reduce__It_A_Fn_(Unit, salvo.main.halving(20), 0, fun(__leff0_: Unit, acc: Int, n: Int): Int {
        return (acc + n)
    }, fun(__fx0_: Unit, __a0_: Halving): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
        return salvo.main.next__Halving_(__a0_)
    })}")
    val collected: salvo.platform.std.core.list.MutList<Int> = salvo.std.core.seq.mapTo(mutableListOf<Int>(), salvo.main.countdown(3), fun(n: Int): Int {
        return (n * 10)
    }, { __a0_, __a1_ -> salvo.std.core.list.addPlatform_(__a0_, __a1_) }, ::next__Countdown_)
    salvo.std.core.console.println__Str_(__handle__2_, "6. collected ${salvo.std.core.list.sizePlatform_(collected)}")
    val evens: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>())
    val __pass__18_: salvo.std.core.range.RangeIter = salvo.std.core.range.range__Int_Int_Int_(0, 10, 2)
    while (true) {
        val __step__19_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.range.next(__pass__18_)
        when {
            (__step__19_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__20_: Int = ((__step__19_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__20_
                salvo.std.core.string.appendPlatform_(evens, "${i} ")
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.console.println__Str_(__handle__2_, "7. evens ${evens.toString()}")
}

