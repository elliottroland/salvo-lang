package salvo.std.core.ref

fun<T> Disjoint_qualifies_(b: T, a: T, disjoint: (T, T) -> Boolean): Boolean {
    return disjoint(a, b)
}

