package salvo.std.core.list

fun<T> List(): List<T> {
    return mutableListOf<T>()
}

fun<T> List__T_TArray_(first: T, rest: Array<T>): List<T> {
    return salvo.std.core.list.Mut_List(first, rest)
}

fun<T> Mut_List(first: T, rest: Array<T>): salvo.platform.std.core.list.MutList<T> {
    val list: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    salvo.std.core.list.addPlatform_(list, first)
    salvo.std.core.list.appendPlatform_(list, rest)
    return list
}

fun<T> appendPlatform_(list: salvo.platform.std.core.list.MutList<T>, items: Array<T>) = salvo.platform.std.core.list.append(list, items)

fun<T, E> listBy(e_: E, size: Int, init: (E, Int) -> T): List<T> {
    return salvo.std.core.list.mutListBy(e_, size, init)
}

fun<T, E> mutListBy(e_: E, size: Int, init: (E, Int) -> T): salvo.platform.std.core.list.MutList<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    var i: Int = 0
    while (true) {
        if (!((i < size))) {
            break
        }
        salvo.std.core.list.addPlatform_(out, init(e_, i))
        i = (i + 1)
    }
    return out
}

fun<T> getPlatform_(list: List<T>, index: Int): T? = salvo.platform.std.core.list.get(list, index)

fun<T> get(list: List<T>, index: Int): T {
    return salvo.std.core.list.getAtPlatform_(list, (index + 0))
}

fun<T> getAtPlatform_(list: List<T>, index: Int): T = salvo.platform.std.core.list.getAt(list, index)

fun<T> swap__MutList_IdxInt_IdxInt_(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int) {
    salvo.std.core.checked.ignore(salvo.std.core.list.swap__MutList_Int_Int_(list, (i + 0), (j + 0)))
    null
    return
}

fun<T> replacePlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int, value: T): T = salvo.platform.std.core.list.replace(list, index, value)

fun<T> atPlatform_(list: List<T>, index: Int): T? = salvo.platform.std.core.list.at(list, index)

fun<T> at(list: List<T>, index: Int): T {
    return salvo.std.core.list.atProvenPlatform_(list, (index + 0))
}

fun<T> atProvenPlatform_(list: List<T>, index: Int): T = salvo.platform.std.core.list.atProven(list, index)

fun<T, E> update(e_: E, list: List<T>, index: Int, f: (E, T) -> Unit) {
    f(e_, salvo.std.core.list.at(list, index))
    null
    return
}

fun<T> addPlatform_(list: salvo.platform.std.core.list.MutList<T>, elem: T) = salvo.platform.std.core.list.add(list, elem)

fun<T> removeFirstPlatform_(list: salvo.platform.std.core.list.MutList<T>): T? = salvo.platform.std.core.list.removeFirst(list)

fun<T> removeAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int): T? = salvo.platform.std.core.list.removeAt(list, index)

fun<T> insertAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int, elem: T): T? = salvo.platform.std.core.list.insertAt(list, index, elem)

fun<T> removeRangePlatform_(list: salvo.platform.std.core.list.MutList<T>, from: Int, to: Int): salvo.platform.std.core.list.MutList<T> = salvo.platform.std.core.list.removeRange(list, from, to)

fun<T> swap__MutList_Int_Int_(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int): salvo.std.core.checked.Checked<Boolean> {
    return salvo.std.core.checked.checked(salvo.std.core.list.swapAtPlatform_(list, i, j))
}

fun<T> swapAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int): Boolean = salvo.platform.std.core.list.swapAt(list, i, j)

fun<T, E> drain(e_: E, list: List<T>, each: (E, T) -> Unit) {
    val m: salvo.platform.std.core.list.MutList<T> = salvo.std.core.list.intoMutPlatform_(list)
    salvo.std.core.list.reverse(m)
    while (true) {
        if (!((salvo.std.core.list.sizePlatform_(m) > 0))) {
            break
        }
        each(e_, kotlin.run {
            val __pick1_: T? = salvo.std.core.list.removeLastPlatform_(m)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: T = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:607:32")
                }
            }
        })
    }
    salvo.std.core.list.endEmptyPlatform_(m)
}

fun<T> intoMutPlatform_(list: List<T>): salvo.platform.std.core.list.MutList<T> = salvo.platform.std.core.list.intoMut(list)

fun<T> endEmptyPlatform_(list: salvo.platform.std.core.list.MutList<T>) = salvo.platform.std.core.list.endEmpty(list)

fun<T> removeLastPlatform_(list: salvo.platform.std.core.list.MutList<T>): T? = salvo.platform.std.core.list.removeLast(list)

fun<T> firstPlatform_(list: List<T>): T? = salvo.platform.std.core.list.first(list)

fun<T> first(list: List<T>): T {
    return kotlin.run {
        val __pick2_: T? = salvo.std.core.list.getPlatform_(list, 0)
        when {
            (__pick2_ != null) -> {
                val __pick2__1_: T = __pick2_!!
                __pick2__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.list:650:28")
            }
        }
    }
}

fun<T> sizePlatform_(list: List<T>): Int = salvo.platform.std.core.list.size(list)

fun<T> last(list: List<T>): T? {
    return salvo.std.core.list.getPlatform_(list, (salvo.std.core.list.sizePlatform_(list) - 1))
}

fun<T> isEmpty(list: List<T>): Boolean {
    return (salvo.std.core.list.sizePlatform_(list) == 0)
}

fun<T> removeFront(list: salvo.platform.std.core.list.MutList<T>, n: Int): salvo.platform.std.core.list.MutList<T> {
    return salvo.std.core.list.removeRangePlatform_(list, 0, n)
}

fun<T> removeBack(list: salvo.platform.std.core.list.MutList<T>, n: Int): salvo.platform.std.core.list.MutList<T> {
    var at: Int = (salvo.std.core.list.sizePlatform_(list) - n)
    if ((at < 0)) {
        at = 0
    }
    return salvo.std.core.list.removeRangePlatform_(list, at, salvo.std.core.list.sizePlatform_(list))
}

fun<T, E> removeFrontWhile(e_: E, list: salvo.platform.std.core.list.MutList<T>, keep: (E, T) -> Boolean): salvo.platform.std.core.list.MutList<T> {
    var n: Int = 0
    while (true) {
        if (!(((n < salvo.std.core.list.sizePlatform_(list)) && keep(e_, kotlin.run {
            val __pick3_: T? = salvo.std.core.list.getPlatform_(list, n)
            when {
                (__pick3_ != null) -> {
                    val __pick3__1_: T = __pick3_!!
                    __pick3__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:720:50")
                }
            }
        })))) {
            break
        }
        n = (n + 1)
    }
    return salvo.std.core.list.removeRangePlatform_(list, 0, n)
}

fun<T, E> removeBackWhile(e_: E, list: salvo.platform.std.core.list.MutList<T>, keep: (E, T) -> Boolean): salvo.platform.std.core.list.MutList<T> {
    var at: Int = salvo.std.core.list.sizePlatform_(list)
    while (true) {
        if (!(((at > 0) && keep(e_, kotlin.run {
            val __pick4_: T? = salvo.std.core.list.getPlatform_(list, (at - 1))
            when {
                (__pick4_ != null) -> {
                    val __pick4__1_: T = __pick4_!!
                    __pick4__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:739:47")
                }
            }
        })))) {
            break
        }
        at = (at - 1)
    }
    return salvo.std.core.list.removeRangePlatform_(list, at, salvo.std.core.list.sizePlatform_(list))
}

fun<T> subList(list: List<T>, from: Int, to: Int, copy: (T) -> T): salvo.platform.std.core.list.MutList<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    var i: Int = from
    if ((i < 0)) {
        i = 0
    }
    while (true) {
        if (!(((i < to) && (i < salvo.std.core.list.sizePlatform_(list))))) {
            break
        }
        salvo.std.core.list.addPlatform_(out, copy(kotlin.run {
            val __pick5_: T? = salvo.std.core.list.getPlatform_(list, i)
            when {
                (__pick5_ != null) -> {
                    val __pick5__1_: T = __pick5_!!
                    __pick5__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:769:39")
                }
            }
        }))
        i = (i + 1)
    }
    return out
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> findFirst(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.indices(list)
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if (pick(e_, salvo.std.core.list.get(list, i))) {
                    return i
                }
            }
            else -> {
                break
            }
        }
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> findLast(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.revIndices(list)
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if (pick(e_, salvo.std.core.list.get(list, i))) {
                    return i
                }
            }
            else -> {
                break
            }
        }
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> indexOf(list: List<T>, elem: T, eq: (T, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.indices(list)
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if (eq(salvo.std.core.list.get(list, i), elem)) {
                    return i
                }
            }
            else -> {
                break
            }
        }
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> lastIndexOf(list: List<T>, elem: T, eq: (T, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.revIndices(list)
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if (eq(salvo.std.core.list.get(list, i), elem)) {
                    return i
                }
            }
            else -> {
                break
            }
        }
    }
    return null
}

fun<T> contains(list: List<T>, elem: T, eq: (T, T) -> Boolean): Boolean {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (eq(kotlin.run {
            val __pick6_: T? = salvo.std.core.list.getPlatform_(list, i)
            when {
                (__pick6_ != null) -> {
                    val __pick6__1_: T = __pick6_!!
                    __pick6__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:854:31")
                }
            }
        }, elem)) {
            return true
        }
        i = (i + 1)
    }
    return false
}

fun<T, E> any(e_: E, list: List<T>, pick: (E, T) -> Boolean): Boolean {
    return !((salvo.std.core.list.findFirst(e_, list, pick) == null))
}

fun<T, E> all(e_: E, list: List<T>, pick: (E, T) -> Boolean): Boolean {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (!(pick(e_, kotlin.run {
            val __pick7_: T? = salvo.std.core.list.getPlatform_(list, i)
            when {
                (__pick7_ != null) -> {
                    val __pick7__1_: T = __pick7_!!
                    __pick7__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:882:34")
                }
            }
        }))) {
            return false
        }
        i = (i + 1)
    }
    return true
}

fun<T, E> count(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int {
    var n: Int = 0
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (pick(e_, kotlin.run {
            val __pick8_: T? = salvo.std.core.list.getPlatform_(list, i)
            when {
                (__pick8_ != null) -> {
                    val __pick8__1_: T = __pick8_!!
                    __pick8__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:901:33")
                }
            }
        })) {
            n = (n + 1)
        }
        i = (i + 1)
    }
    return n
}

fun<T, E> partition(e_: E, list: List<T>, pick: (E, T) -> Boolean, copy: (T) -> T): kotlin.Pair<salvo.platform.std.core.list.MutList<T>, salvo.platform.std.core.list.MutList<T>> {
    val yes: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    val no: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        val x: T = kotlin.run {
            val __pick9_: T? = salvo.std.core.list.getPlatform_(list, i)
            when {
                (__pick9_ != null) -> {
                    val __pick9__1_: T = __pick9_!!
                    __pick9__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.list:926:33")
                }
            }
        }
        if (pick(e_, x)) {
            salvo.std.core.list.addPlatform_(yes, copy(x))
        } else {
            salvo.std.core.list.addPlatform_(no, copy(x))
        }
        i = (i + 1)
    }
    return kotlin.Pair(yes, no)
}

fun<T> reverse(list: salvo.platform.std.core.list.MutList<T>) {
    var i: Int = 0
    var j: Int = (salvo.std.core.list.sizePlatform_(list) - 1)
    while (true) {
        if (!((i < j))) {
            break
        }
        salvo.std.core.checked.ignore(salvo.std.core.list.swap__MutList_Int_Int_(list, i, j))
        i = (i + 1)
        j = (j - 1)
    }
}

fun<T> iter(list: List<T>): ListIter<T> {
    return ListIter<T>(items = list, at = 0)
}

data class ListIter<T>(
    var items: List<T>,
    var at: Int,
)

fun<T> next__ListIter_(p: ListIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = salvo.std.core.list.getPlatform_(p.items, p.at)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val elem__1_: T = elem!!
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

fun<T> reversed(list: List<T>): ListReversedIter<T> {
    return ListReversedIter<T>(items = list, at = (salvo.std.core.list.sizePlatform_(list) - 1))
}

data class ListReversedIter<T>(
    var items: List<T>,
    var at: Int,
)

fun<T> next__ListReversedIter_(p: ListReversedIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = salvo.std.core.list.getPlatform_(p.items, p.at)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at - 1)
    val elem__1_: T = elem!!
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

data class Enumerated<T>(
    val index: Int,
    val elem: T,
)

fun<T> enumerate(list: List<T>): ListEnumerateIter<T> {
    return ListEnumerateIter<T>(items = list, at = 0, step = 1)
}

fun<T> enumerateRev(list: List<T>): ListEnumerateIter<T> {
    return ListEnumerateIter<T>(items = list, at = (salvo.std.core.list.sizePlatform_(list) - 1), step = (-1))
}

data class ListEnumerateIter<T>(
    var items: List<T>,
    var at: Int,
    var step: Int,
)

fun<T> next__ListEnumerateIter_(p: ListEnumerateIter<T>): salvo.Union2<Enumerated<T>, salvo.std.core.iterator.Finished> {
    val elem: T? = salvo.std.core.list.getPlatform_(p.items, p.at)
    if ((elem == null)) {
        return salvo.Union2.U2<Enumerated<T>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val index: Int = p.at
    p.at = (p.at + p.step)
    val elem__1_: T = elem!!
    return salvo.Union2.U1<Enumerated<T>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(Enumerated<T>(index = index, elem = elem__1_)))
}

fun<T> toStr(list: List<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(arrayOf<String>("["))
    var i: Int = 0
    for (x in salvo.platform.std.core.list.each(list)) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "]")
    return out.toString()
}

fun<T> sortByPlatform_(list: List<T>, cmp: (T, T) -> Int): salvo.platform.std.core.list.MutList<T> = salvo.platform.std.core.list.sortBy(list, cmp)

fun<T> insertSortedByPlatform_(list: salvo.platform.std.core.list.MutList<T>, elem: T, cmp: (T, T) -> Int) = salvo.platform.std.core.list.insertSortedBy(list, elem, cmp)

fun<T> searchSortedByPlatform_(list: List<T>, elem: T, cmp: (T, T) -> Int): Int? = salvo.platform.std.core.list.searchSortedBy(list, elem, cmp)

fun<T> sort(list: List<T>, cmp: (T, T) -> Int): List<T> {
    return salvo.std.core.list.sortByPlatform_(list, cmp)
}

fun<T> mutSort(list: List<T>, cmp: (T, T) -> Int): salvo.platform.std.core.list.MutList<T> {
    return salvo.std.core.list.sortByPlatform_(list, cmp)
}

fun<T> addSorted(list: salvo.platform.std.core.list.MutList<T>, elem: T, cmp: (T, T) -> Int) {
    salvo.std.core.list.insertSortedByPlatform_(list, elem, cmp)
}

fun<T> binarySearch(list: List<T>, elem: T, cmp: (T, T) -> Int): Int? {
    val found: Int = kotlin.run {
        val __pick10_: Int? = salvo.std.core.list.searchSortedByPlatform_(list, elem, cmp)
        when {
            (__pick10_ != null) -> {
                val __pick10__1_: Int = __pick10_!!
                __pick10__1_
            }
            else -> {
                return null
            }
        }
    }
    if (salvo.std.core.index.Idx_qualifies_(found, list, ::sizePlatform_)) {
        return found
    }
    return null
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> eq(a: List<T>, b: List<T>, eq: (T, T) -> Boolean): Boolean {
    if ((salvo.std.core.list.sizePlatform_(a) != salvo.std.core.list.sizePlatform_(b))) {
        return false
    }
    val __pass__1_: ListEnumerateIter<T> = salvo.std.core.list.enumerate(a)
    while (true) {
        val __step__2_: salvo.Union2<Enumerated<T>, salvo.std.core.iterator.Finished> = salvo.std.core.list.next__ListEnumerateIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Enumerated<T> = ((__step__2_ as salvo.Union2.U1<*, *>).value as Enumerated<T>)
                val p: Enumerated<T> = __emitted__3_
                val j: Int = p.index
                if (salvo.std.core.index.Idx_qualifies_(j, b, ::sizePlatform_)) {
                    if (!(eq(p.elem, salvo.std.core.list.get(b, j)))) {
                        return false
                    }
                }
            }
            else -> {
                break
            }
        }
    }
    return true
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> cmp(a: List<T>, b: List<T>, cmp: (T, T) -> Int): Int {
    val __pass__1_: ListEnumerateIter<T> = salvo.std.core.list.enumerate(a)
    while (true) {
        val __step__2_: salvo.Union2<Enumerated<T>, salvo.std.core.iterator.Finished> = salvo.std.core.list.next__ListEnumerateIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Enumerated<T> = ((__step__2_ as salvo.Union2.U1<*, *>).value as Enumerated<T>)
                val p: Enumerated<T> = __emitted__3_
                val j: Int = p.index
                if (salvo.std.core.index.Idx_qualifies_(j, b, ::sizePlatform_)) {
                    val c: Int = cmp(p.elem, salvo.std.core.list.get(b, j))
                    if ((c != 0)) {
                        return c
                    }
                } else {
                    return 1
                }
            }
            else -> {
                break
            }
        }
    }
    if ((salvo.std.core.list.sizePlatform_(a) < salvo.std.core.list.sizePlatform_(b))) {
        return (-1)
    }
    return 0
}

