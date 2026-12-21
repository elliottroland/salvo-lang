package salvo.std.core.list

fun<T> List_new_empty(): List<T> {
    return mutableListOf<T>()
}

fun<T> List_new(first: T, rest: MutableList<T>): List<T> {
    return salvo.std.core.list.List_Mut_new(first, rest)
}

fun<T> List_Mut_new(first: T, rest: MutableList<T>): salvo.platform.std.core.list.MutList<T> {
    val list: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    salvo.std.core.list.addPlatform_(list, first)
    salvo.std.core.list.appendPlatform_(list, rest)
    return list
}

fun<T> appendPlatform_(list: salvo.platform.std.core.list.MutList<T>, items: MutableList<T>) = salvo.platform.std.core.list.append(list, items)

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

fun<T> List_get_platform_(list: List<T>, index: Int): T? = salvo.platform.std.core.list.List_get(list, index)

fun<T> Idx_get(list: List<T>, index: Int): T {
    return salvo.std.core.list.getAtPlatform_(list, (index + 0))
}

fun<T> getAtPlatform_(list: List<T>, index: Int): T = salvo.platform.std.core.list.getAt(list, index)

fun<T> Idx_swap(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int) {
    salvo.std.core.checked.ignore(salvo.std.core.list.List_swap(list, (i + 0), (j + 0)))
    null
    return
}

fun<T> replacePlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int, value: T): T = salvo.platform.std.core.list.replace(list, index, value)

fun<T, E> update(e_: E, list: List<T>, index: Int, f: (E, T) -> Unit) {
    f(e_, salvo.std.core.list.Idx_get(list, index))
    null
    return
}

fun<T> addPlatform_(list: salvo.platform.std.core.list.MutList<T>, elem: T) = salvo.platform.std.core.list.add(list, elem)

fun<T> removeFirstPlatform_(list: salvo.platform.std.core.list.MutList<T>): T? = salvo.platform.std.core.list.removeFirst(list)

fun<T> removeAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int): T? = salvo.platform.std.core.list.removeAt(list, index)

fun<T> insertAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, index: Int, elem: T): T? = salvo.platform.std.core.list.insertAt(list, index, elem)

fun<T> removeRangePlatform_(list: salvo.platform.std.core.list.MutList<T>, from: Int, to: Int): salvo.platform.std.core.list.MutList<T> = salvo.platform.std.core.list.removeRange(list, from, to)

fun<T> List_swap(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int): salvo.std.core.checked.Checked<Boolean> {
    return salvo.std.core.checked.checked(salvo.std.core.list.swapAtPlatform_(list, i, j))
}

fun<T> swapAtPlatform_(list: salvo.platform.std.core.list.MutList<T>, i: Int, j: Int): Boolean = salvo.platform.std.core.list.swapAt(list, i, j)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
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
                    val __kept1_: T = (salvo.unsome((__pick1_ as Any?)!!) as T)
                    __kept1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:611:32")
                }
            }
        })
    }
    salvo.std.core.list.endEmptyPlatform_(m)
}

fun<T> intoMutPlatform_(list: List<T>): salvo.platform.std.core.list.MutList<T> = salvo.platform.std.core.list.intoMut(list)

fun<T> endEmptyPlatform_(list: salvo.platform.std.core.list.MutList<T>) = salvo.platform.std.core.list.endEmpty(list)

fun<T> removeLastPlatform_(list: salvo.platform.std.core.list.MutList<T>): T? = salvo.platform.std.core.list.removeLast(list)

fun<T> List_first(list: List<T>): T? {
    return salvo.std.core.list.List_get_platform_(list, 0)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> NonEmpty_first(list: List<T>): T {
    return kotlin.run {
        val __pick2_: T? = salvo.std.core.list.List_get_platform_(list, 0)
        when {
            (__pick2_ != null) -> {
                val __kept2_: T = (salvo.unsome((__pick2_ as Any?)!!) as T)
                __kept2_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std/core/list:656:28")
            }
        }
    }
}

fun<T> sizePlatform_(list: List<T>): Int = salvo.platform.std.core.list.size(list)

fun<T> last(list: List<T>): T? {
    return salvo.std.core.list.List_get_platform_(list, (salvo.std.core.list.sizePlatform_(list) - 1))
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

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> removeFrontWhile(e_: E, list: salvo.platform.std.core.list.MutList<T>, keep: (E, T) -> Boolean): salvo.platform.std.core.list.MutList<T> {
    var n: Int = 0
    while (true) {
        if (!(((n < salvo.std.core.list.sizePlatform_(list)) && keep(e_, kotlin.run {
            val __pick3_: T? = salvo.std.core.list.List_get_platform_(list, n)
            when {
                (__pick3_ != null) -> {
                    val __kept3_: T = (salvo.unsome((__pick3_ as Any?)!!) as T)
                    __kept3_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:726:50")
                }
            }
        })))) {
            break
        }
        n = (n + 1)
    }
    return salvo.std.core.list.removeRangePlatform_(list, 0, n)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> removeBackWhile(e_: E, list: salvo.platform.std.core.list.MutList<T>, keep: (E, T) -> Boolean): salvo.platform.std.core.list.MutList<T> {
    var at: Int = salvo.std.core.list.sizePlatform_(list)
    while (true) {
        if (!(((at > 0) && keep(e_, kotlin.run {
            val __pick4_: T? = salvo.std.core.list.List_get_platform_(list, (at - 1))
            when {
                (__pick4_ != null) -> {
                    val __kept4_: T = (salvo.unsome((__pick4_ as Any?)!!) as T)
                    __kept4_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:745:47")
                }
            }
        })))) {
            break
        }
        at = (at - 1)
    }
    return salvo.std.core.list.removeRangePlatform_(list, at, salvo.std.core.list.sizePlatform_(list))
}

fun<T> List_slice_all(list: List<T>): MutableList<T> {
    return salvo.salvoSlice(list, 0, salvo.std.core.list.sizePlatform_(list), "std/core/list:788:12")
}

fun<T> Mut_slice_all(list: salvo.platform.std.core.list.MutList<T>): MutableList<T> {
    return salvo.salvoSlice(list, 0, salvo.std.core.list.sizePlatform_(list), "std/core/list:793:12")
}

fun<T, E> findFirst(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.indices(list)
    while (true) {
        val __step__2_: Int? = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Int = __step__2_!!
                val i: Int = __emitted__3_
                if (pick(e_, salvo.std.core.list.Idx_get(list, i))) {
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

fun<T, E> findLast(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.revIndices(list)
    while (true) {
        val __step__2_: Int? = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Int = __step__2_!!
                val i: Int = __emitted__3_
                if (pick(e_, salvo.std.core.list.Idx_get(list, i))) {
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

fun<T> indexOf(list: List<T>, elem: T, eq: (T, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.indices(list)
    while (true) {
        val __step__2_: Int? = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Int = __step__2_!!
                val i: Int = __emitted__3_
                if (eq(salvo.std.core.list.Idx_get(list, i), elem)) {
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

fun<T> lastIndexOf(list: List<T>, elem: T, eq: (T, T) -> Boolean): Int? {
    val __pass__1_: salvo.std.core.index.IndicesIter<T> = salvo.std.core.index.revIndices(list)
    while (true) {
        val __step__2_: Int? = salvo.std.core.index.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Int = __step__2_!!
                val i: Int = __emitted__3_
                if (eq(salvo.std.core.list.Idx_get(list, i), elem)) {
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
fun<T> contains(list: List<T>, elem: T, eq: (T, T) -> Boolean): Boolean {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (eq(kotlin.run {
            val __pick5_: T? = salvo.std.core.list.List_get_platform_(list, i)
            when {
                (__pick5_ != null) -> {
                    val __kept5_: T = (salvo.unsome((__pick5_ as Any?)!!) as T)
                    __kept5_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:875:31")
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

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> all(e_: E, list: List<T>, pick: (E, T) -> Boolean): Boolean {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (!(pick(e_, kotlin.run {
            val __pick6_: T? = salvo.std.core.list.List_get_platform_(list, i)
            when {
                (__pick6_ != null) -> {
                    val __kept6_: T = (salvo.unsome((__pick6_ as Any?)!!) as T)
                    __kept6_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:903:34")
                }
            }
        }))) {
            return false
        }
        i = (i + 1)
    }
    return true
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> count(e_: E, list: List<T>, pick: (E, T) -> Boolean): Int {
    var n: Int = 0
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        if (pick(e_, kotlin.run {
            val __pick7_: T? = salvo.std.core.list.List_get_platform_(list, i)
            when {
                (__pick7_ != null) -> {
                    val __kept7_: T = (salvo.unsome((__pick7_ as Any?)!!) as T)
                    __kept7_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:922:33")
                }
            }
        })) {
            n = (n + 1)
        }
        i = (i + 1)
    }
    return n
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> partition(e_: E, list: List<T>, pick: (E, T) -> Boolean, copy: (T) -> T): kotlin.Pair<salvo.platform.std.core.list.MutList<T>, salvo.platform.std.core.list.MutList<T>> {
    val yes: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    val no: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(list)))) {
            break
        }
        val x: T = kotlin.run {
            val __pick8_: T? = salvo.std.core.list.List_get_platform_(list, i)
            when {
                (__pick8_ != null) -> {
                    val __kept8_: T = (salvo.unsome((__pick8_ as Any?)!!) as T)
                    __kept8_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/core/list:947:33")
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
        salvo.std.core.checked.ignore(salvo.std.core.list.List_swap(list, i, j))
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

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> ListIter_next(p: ListIter<T>): T? {
    val elem: T? = salvo.std.core.list.List_get_platform_(p.items, p.at)
    if ((elem == null)) {
        return null
    }
    p.at = (p.at + 1)
    val elem__1_: T = (salvo.unsome((elem as Any?)!!) as T)
    return (salvo.some(elem__1_) as T?)
}

fun<T> reversed(list: List<T>): ListReversedIter<T> {
    return ListReversedIter<T>(items = list, at = (salvo.std.core.list.sizePlatform_(list) - 1))
}

data class ListReversedIter<T>(
    var items: List<T>,
    var at: Int,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> ListReversedIter_next(p: ListReversedIter<T>): T? {
    val elem: T? = salvo.std.core.list.List_get_platform_(p.items, p.at)
    if ((elem == null)) {
        return null
    }
    p.at = (p.at - 1)
    val elem__1_: T = (salvo.unsome((elem as Any?)!!) as T)
    return (salvo.some(elem__1_) as T?)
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

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> ListEnumerateIter_next(p: ListEnumerateIter<T>): Enumerated<T>? {
    val elem: T? = salvo.std.core.list.List_get_platform_(p.items, p.at)
    if ((elem == null)) {
        return null
    }
    val index: Int = p.at
    p.at = (p.at + p.step)
    val elemSome: T = (salvo.unsome((elem as Any?)!!) as T)
    return Enumerated<T>(index = index, elem = elemSome)
}

fun<T> toStr(list: List<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>("["))
    var i: Int = 0
    for (x in salvo.platform.std.core.list.each(list)) {
        if ((i > 0)) {
            salvo.std.core.string.Str_append_platform_(out, ", ")
        }
        salvo.std.core.string.Str_append_platform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.Str_append_platform_(out, "]")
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
        val __pick9_: Int? = salvo.std.core.list.searchSortedByPlatform_(list, elem, cmp)
        when {
            (__pick9_ != null) -> {
                val __kept9_: Int = __pick9_!!
                __kept9_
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

fun<T> eq(a: List<T>, b: List<T>, eq: (T, T) -> Boolean): Boolean {
    if ((salvo.std.core.list.sizePlatform_(a) != salvo.std.core.list.sizePlatform_(b))) {
        return false
    }
    val __pass__1_: ListEnumerateIter<T> = salvo.std.core.list.enumerate(a)
    while (true) {
        val __step__2_: Enumerated<T>? = salvo.std.core.list.ListEnumerateIter_next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Enumerated<T> = __step__2_!!
                val p: Enumerated<T> = __emitted__3_
                val j: Int = p.index
                if (salvo.std.core.index.Idx_qualifies_(j, b, ::sizePlatform_)) {
                    if (!(eq(p.elem, salvo.std.core.list.Idx_get(b, j)))) {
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

fun<T> cmp(a: List<T>, b: List<T>, cmp: (T, T) -> Int): Int {
    val __pass__1_: ListEnumerateIter<T> = salvo.std.core.list.enumerate(a)
    while (true) {
        val __step__2_: Enumerated<T>? = salvo.std.core.list.ListEnumerateIter_next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: Enumerated<T> = __step__2_!!
                val p: Enumerated<T> = __emitted__3_
                val j: Int = p.index
                if (salvo.std.core.index.Idx_qualifies_(j, b, ::sizePlatform_)) {
                    val c: Int = cmp(p.elem, salvo.std.core.list.Idx_get(b, j))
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

