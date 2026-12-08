package salvo.std.core.array

fun<T> iter(array: MutableList<T>): ArrayIter<T> {
    return ArrayIter<T>(items = array, at = 0)
}

data class ArrayIter<T>(
    var items: MutableList<T>,
    var at: Int,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> next(p: ArrayIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = (salvo.someAt(p.items, p.at) as T?)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val elem__1_: T = (salvo.unsome((elem as Any?)!!) as T)
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

fun<T, E> drain(e_: E, items: MutableList<T>, each: (E, T) -> Unit) {
    val list: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    salvo.std.core.list.appendPlatform_(list, items)
    salvo.std.core.list.drain(e_, list, each)
}

fun<T> slice__TArray_Int_Int_(array: MutableList<T>, from: Int, to: Int): MutableList<T> {
    return salvo.salvoSlice(array, from, to, "std.core.array:193:12")
}

fun<T> slice__MutTArray_Int_Int_(array: MutableList<T>, from: Int, to: Int): MutableList<T> {
    return salvo.salvoSlice(array, from, to, "std.core.array:198:12")
}

fun<T> slice__TArray_(array: MutableList<T>): MutableList<T> {
    return salvo.salvoSlice(array, 0, array.size, "std.core.array:204:12")
}

fun<T> slice__MutTArray_(array: MutableList<T>): MutableList<T> {
    return salvo.salvoSlice(array, 0, array.size, "std.core.array:209:12")
}

fun<T> sort(array: MutableList<T>, cmp: (T, T) -> Int) {
    (array).sortWith { __x_, __y_ -> (cmp)(__x_, __y_) }
}

fun<T> reverse(array: MutableList<T>) {
    var i: Int = 0
    var j: Int = (array.size - 1)
    while (true) {
        if (!((i < j))) {
            break
        }
        salvo.salvoSwap(array, i, j, "std.core.array:271:9")
        i = (i + 1)
        j = (j - 1)
    }
}

fun<T> fill(array: MutableList<T>, value: T, copy: (T) -> T) {
    var i: Int = 0
    while (true) {
        if (!((i < array.size))) {
            break
        }
        array[salvo.salvoIx(i, array.size, "std.core.array:290:15")] = copy(value)
        i = (i + 1)
    }
}

data class Split<T>(
    val left: MutableList<T>,
    val right: MutableList<T>,
)

fun<T> splitAt(xs: MutableList<T>, at: Int): Split<T> {
    val cut: Int = (if ((at < 0)) {
        0
    } else if ((at > xs.size)) {
        xs.size
    } else {
        at
    })
    val left: MutableList<T> = salvo.salvoSlice(xs, 0, cut, "std.core.array:335:16")
    val right: MutableList<T> = salvo.salvoSlice(xs, cut, xs.size, "std.core.array:336:17")
    (if (!(salvo.std.core.ref.Disjoint_qualifies_(right, left, { __a0_, __a1_ -> salvo.salvoDisjoint(__a0_, __a1_) }))) throw AssertionError(("salvo: " + ("the value is not Disjoint(left)") + " at std.core.array:337:5")) else Unit)
    return Split<T>(left = left, right = right)
}

fun<T> toStr(array: MutableList<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("["))
    var i: Int = 0
    for (x in array) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "]")
    return out.toString()
}

