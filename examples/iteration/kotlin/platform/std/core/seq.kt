// [platform-value-type] `std.core.seq`'s list fast path: `filter` over a `List`
// keeps the elements that pass (ROADMAP 0.7).
package salvo.platform.std.core.seq

fun <T> filter(list: List<T>, keep: (T) -> Boolean): MutableList<T> =
    list.filter(keep).toMutableList()

// [proj-type-arg] `filter` over a list of `Mut` elements: the elements that
// pass are the list's own objects, so a write through one writes the list.
fun <T> filterPositions(list: List<T>, keep: (T) -> Boolean): MutableList<T> =
    list.filter(keep).toMutableList()
