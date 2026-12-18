package salvo.std.core.index

fun<C> Idx_qualifies_(index: Int, c: C, size: (C) -> Int): Boolean {
    return ((index >= 0) && (index < size(c)))
}

fun<T> indices(list: List<T>): IndicesIter<T> {
    return IndicesIter<T>(list = list, at = 0, step = 1)
}

data class IndicesIter<T>(
    var list: List<T>,
    var at: Int,
    var step: Int,
)

fun<T> next(p: IndicesIter<T>): Int? {
    if (((p.at < 0) || (p.at >= salvo.std.core.list.sizePlatform_(p.list)))) {
        return null
    }
    val index: Int = p.at
    p.at = (p.at + p.step)
    return index
}

fun<T> revIndices(list: List<T>): IndicesIter<T> {
    return IndicesIter<T>(list = list, at = (salvo.std.core.list.sizePlatform_(list) - 1), step = (-1))
}

