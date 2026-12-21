// [platform-value-type] std's list, for `std.core.list`'s
// `platform type List<T> canbe Mut` (ROADMAP 0.7): Kotlin's `List`, and
// `MutableList` for the mutable kind.
package salvo.platform.std.core.list

typealias List<T> = kotlin.collections.List<T>
typealias MutList<T> = kotlin.collections.MutableList<T>

// [platform-iterable] The host's loop over a list: the list itself.
fun <T> each(list: List<T>): Iterable<T> = list

// [kt-option-box] A generic `T?` is built with `salvo.some`: an element that is itself `None`
// (a `List<Int?>`'s) is a box, so it stays apart from the absent element.
@Suppress("UNCHECKED_CAST")
fun <T> List_get(list: List<T>, index: Int): T? = if (index >= 0 && index < list.size) salvo.some(list[index]) as T? else null

// [col-idx] The total read: the index was proven in range, and the element is
// answered as it is, so a stored `null` stays a value.
fun <T> getAt(list: List<T>, index: Int): T = list[index]

fun <T> size(list: List<T>): Int = list.size

fun <T> add(list: MutList<T>, elem: T) {
    list.add(elem)
}

// [linear-container] An array's elements moved onto the end, in order: the
// array is spent.
fun <T> append(list: MutList<T>, items: List<T>) {
    list.addAll(items)
}

@Suppress("UNCHECKED_CAST")
fun <T> removeFirst(list: MutList<T>): T? = if (list.isEmpty()) null else salvo.some(list.removeAt(0)) as T?

@Suppress("UNCHECKED_CAST")
fun <T> removeLast(list: MutList<T>): T? = if (list.isEmpty()) null else salvo.some(list.removeAt(list.size - 1)) as T?

@Suppress("UNCHECKED_CAST")
fun <T> removeAt(list: MutList<T>, index: Int): T? =
    if (index >= 0 && index < list.size) salvo.some(list.removeAt(index)) as T? else null

// [col-insert] The element back when the index is outside 0..=size.
@Suppress("UNCHECKED_CAST")
fun <T> insertAt(list: MutList<T>, index: Int, elem: T): T? =
    if (index >= 0 && index <= list.size) {
        list.add(index, elem)
        null
    } else {
        salvo.some(elem) as T?
    }

// [col-remove-range] Clamped to the list.
fun <T> removeRange(list: MutList<T>, from: Int, to: Int): MutList<T> {
    val f = from.coerceIn(0, list.size)
    val t = to.coerceIn(f, list.size)
    val out = list.subList(f, t).toMutableList()
    list.subList(f, t).clear()
    return out
}

// [col-bounds] Out of range moves nothing and answers `false`.
fun <T> swapAt(list: MutList<T>, i: Int, j: Int): Boolean {
    if (i < 0 || j < 0 || i >= list.size || j >= list.size) return false
    val t = list[i]
    list[i] = list[j]
    list[j] = t
    return true
}

// [col-replace] The index was proven in range by the caller's `Idx` claim.
// [col-replace] The index was proven in range by the caller's `Idx` claim.
fun <T> replace(list: MutList<T>, index: Int, value: T): T = list.set(index, value)

fun <T> intoMut(list: List<T>): MutList<T> = if (list is MutableList<T>) list else list.toMutableList()

// [linear-container] Ending one that still holds elements would drop them.
fun <T> endEmpty(list: MutList<T>) {
    check(list.isEmpty()) { "salvo: a list was ended with elements in it" }
}

// A stable sort, in the language's ordering, of a copy.
//
// [backend-parity] A merge sort written out, the same as the Rust one, so an
// ordering that is no total order (a `NaN` ties with everything) sorts the
// same on both backends; TimSort may order such a list its own way, or throw.
fun <T> sortBy(list: List<T>, cmp: (T, T) -> Int): MutList<T> {
    val out = list.toMutableList()
    mergeSort(out, 0, out.size, cmp)
    return out
}

private fun <T> mergeSort(items: MutableList<T>, from: Int, to: Int, cmp: (T, T) -> Int) {
    val n = to - from
    if (n < 2) return
    val mid = from + n / 2
    mergeSort(items, from, mid, cmp)
    mergeSort(items, mid, to, cmp)
    val left = ArrayList(items.subList(from, mid))
    val right = ArrayList(items.subList(mid, to))
    var i = 0
    var j = 0
    var k = from
    while (i < left.size && j < right.size) {
        if (cmp(right[j], left[i]) < 0) {
            items[k] = right[j]
            j++
        } else {
            items[k] = left[i]
            i++
        }
        k++
    }
    while (i < left.size) { items[k] = left[i]; i++; k++ }
    while (j < right.size) { items[k] = right[j]; j++; k++ }
}

// A **lower bound**: an equal run is entered from the front (`binarySearch`
// could land anywhere in it), and the probes are the Rust `lower_bound`'s, so
// both backends land on the same index under any ordering [col-sorted-list].
private fun <T> lowerBound(list: List<T>, elem: T, cmp: (T, T) -> Int): Int {
    var lo = 0
    var hi = list.size
    while (lo < hi) {
        val mid = (lo + hi) ushr 1
        if (cmp(list[mid], elem) < 0) lo = mid + 1 else hi = mid
    }
    return lo
}

fun <T> insertSortedBy(list: MutList<T>, elem: T, cmp: (T, T) -> Int) {
    list.add(lowerBound(list, elem, cmp), elem)
}

fun <T> searchSortedBy(list: List<T>, elem: T, cmp: (T, T) -> Int): Int? =
    lowerBound(list, elem, cmp).let { if (it < list.size && cmp(list[it], elem) == 0) it else null }
