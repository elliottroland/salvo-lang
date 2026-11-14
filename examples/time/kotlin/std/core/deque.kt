package salvo.std.core.deque

fun<T> emptyDequePlatform_(): salvo.platform.std.core.deque.MutDeque<T> = salvo.platform.std.core.deque.emptyDeque()

fun<T> dequeFromPlatform_(first: T, rest: Array<T>): salvo.platform.std.core.deque.MutDeque<T> = salvo.platform.std.core.deque.dequeFrom(first, rest)

fun<T> intoMutPlatform_(d: kotlin.collections.ArrayDeque<T>): salvo.platform.std.core.deque.MutDeque<T> = salvo.platform.std.core.deque.intoMut(d)

fun<T> endEmptyPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>) = salvo.platform.std.core.deque.endEmpty(d)

fun<T> dequeOf(): kotlin.collections.ArrayDeque<T> {
    return salvo.std.core.deque.emptyDequePlatform_()
}

fun<T> dequeOf__T_TArray_(first: T, rest: Array<T>): kotlin.collections.ArrayDeque<T> {
    return salvo.std.core.deque.dequeFromPlatform_(first, rest)
}

fun<T> mutDequeOf(): salvo.platform.std.core.deque.MutDeque<T> {
    return salvo.std.core.deque.emptyDequePlatform_()
}

fun<T> mutDequeOf__T_TArray_(first: T, rest: Array<T>): salvo.platform.std.core.deque.MutDeque<T> {
    return salvo.std.core.deque.dequeFromPlatform_(first, rest)
}

fun<T, E> dequeBy(e_: E, size: Int, init: (E, Int) -> T): kotlin.collections.ArrayDeque<T> {
    return salvo.std.core.deque.mutDequeBy(e_, size, init)
}

fun<T, E> mutDequeBy(e_: E, size: Int, init: (E, Int) -> T): salvo.platform.std.core.deque.MutDeque<T> {
    val d: salvo.platform.std.core.deque.MutDeque<T> = salvo.std.core.deque.emptyDequePlatform_()
    var i: Int = 0
    while (true) {
        if (!((i < size))) {
            break
        }
        salvo.std.core.deque.addLastPlatform_(d, init(e_, i))
        i = (i + 1)
    }
    return d
}

fun<T> addLastPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>, elem: T) = salvo.platform.std.core.deque.addLast(d, elem)

fun<T> addFirstPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>, elem: T) = salvo.platform.std.core.deque.addFirst(d, elem)

fun<T> removeFirstPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>): T? = salvo.platform.std.core.deque.removeFirst(d)

fun<T> removeLastPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>): T? = salvo.platform.std.core.deque.removeLast(d)

fun<T> removeAtPlatform_(d: salvo.platform.std.core.deque.MutDeque<T>, index: Int): T? = salvo.platform.std.core.deque.removeAt(d, index)

fun<T> getPlatform_(d: kotlin.collections.ArrayDeque<T>, index: Int): T? = salvo.platform.std.core.deque.get(d, index)

fun<T> get(d: kotlin.collections.ArrayDeque<T>, index: Int): T {
    return salvo.std.core.deque.getAtPlatform_(d, (index + 0))
}

fun<T> getAtPlatform_(d: kotlin.collections.ArrayDeque<T>, index: Int): T = salvo.platform.std.core.deque.getAt(d, index)

fun<T> atPlatform_(d: kotlin.collections.ArrayDeque<T>, index: Int): T? = salvo.platform.std.core.deque.at(d, index)

fun<T> at(d: kotlin.collections.ArrayDeque<T>, index: Int): T {
    return salvo.std.core.deque.atProvenPlatform_(d, (index + 0))
}

fun<T> atProvenPlatform_(d: kotlin.collections.ArrayDeque<T>, index: Int): T = salvo.platform.std.core.deque.atProven(d, index)

fun<T> replacePlatform_(d: salvo.platform.std.core.deque.MutDeque<T>, index: Int, value: T): T = salvo.platform.std.core.deque.replace(d, index, value)

fun<T> firstPlatform_(d: kotlin.collections.ArrayDeque<T>): T? = salvo.platform.std.core.deque.first(d)

fun<T> lastPlatform_(d: kotlin.collections.ArrayDeque<T>): T? = salvo.platform.std.core.deque.last(d)

fun<T> sizePlatform_(d: kotlin.collections.ArrayDeque<T>): Int = salvo.platform.std.core.deque.size(d)

fun<T, E> drain(e_: E, d: kotlin.collections.ArrayDeque<T>, each: (E, T) -> Unit) {
    val m: salvo.platform.std.core.deque.MutDeque<T> = salvo.std.core.deque.intoMutPlatform_(d)
    while (true) {
        if (!((salvo.std.core.deque.sizePlatform_(m) > 0))) {
            break
        }
        each(e_, kotlin.run {
            val __pick1_: T? = salvo.std.core.deque.removeFirstPlatform_(m)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: T = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.deque:291:33")
                }
            }
        })
    }
    salvo.std.core.deque.endEmptyPlatform_(m)
}

fun<T> toStr(d: kotlin.collections.ArrayDeque<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(arrayOf<String>("["))
    var i: Int = 0
    for (x in salvo.platform.std.core.deque.each(d)) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "]")
    return out.toString()
}

fun<T> toList(d: kotlin.collections.ArrayDeque<T>, copy: (T) -> T): List<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    for (x in salvo.platform.std.core.deque.each(d)) {
        salvo.std.core.list.addPlatform_(out, copy(x))
    }
    return out
}

fun<T> toDeque(list: List<T>, copy: (T) -> T): kotlin.collections.ArrayDeque<T> {
    val out: salvo.platform.std.core.deque.MutDeque<T> = salvo.std.core.deque.emptyDequePlatform_()
    for (x in salvo.platform.std.core.list.each(list)) {
        salvo.std.core.deque.addLastPlatform_(out, copy(x))
    }
    return out
}

fun<T> iter(d: kotlin.collections.ArrayDeque<T>): DequeIter<T> {
    return DequeIter<T>(items = d, at = 0)
}

data class DequeIter<T>(
    var items: kotlin.collections.ArrayDeque<T>,
    var at: Int,
)

fun<T> next__DequeIter_(p: DequeIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = salvo.std.core.deque.getPlatform_(p.items, p.at)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val elem__1_: T = elem!!
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

fun<T> reversed(d: kotlin.collections.ArrayDeque<T>): DequeReversedIter<T> {
    return DequeReversedIter<T>(items = d, at = (salvo.std.core.deque.sizePlatform_(d) - 1))
}

data class DequeReversedIter<T>(
    var items: kotlin.collections.ArrayDeque<T>,
    var at: Int,
)

fun<T> next__DequeReversedIter_(p: DequeReversedIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = salvo.std.core.deque.getPlatform_(p.items, p.at)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at - 1)
    val elem__1_: T = elem!!
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

