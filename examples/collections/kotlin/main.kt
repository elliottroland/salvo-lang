package salvo.main

data class Point(
    val x: Int,
    val y: Int,
)

object __Codec_Point_ : salvo.WireCodec<Point> {
    override fun enc(v: Point, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.x, out)
        salvo.IntCodec.enc(v.y, out)
    }
    override fun dec(inp: salvo.WireIn): Point = Point(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

data class Note(
    val text: String,
)

object __Codec_Note_ : salvo.WireCodec<Note> {
    override fun enc(v: Note, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.text, out)
    }
    override fun dec(inp: salvo.WireIn): Note = Note(salvo.StrCodec.dec(inp))
}

fun byLen(a: String, b: String): Int {
    return (salvo.std.core.string.sizePlatform_(a)).compareTo(salvo.std.core.string.sizePlatform_(b))
}

fun countUnique(xs: List<Int>): Int {
    return salvo.std.core.list.sizePlatform_(xs)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val primes: List<Int> = salvo.std.core.list.List__T_TArray_(2, mutableListOf<Int>(3, 5, 7))
    val vowels: salvo.platform.std.core.set.Set<String> = salvo.std.core.set.Set_platform_(mutableListOf<String>("a", "e", "i", "o", "u"), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val ages: salvo.platform.std.core.map.Map<String, Int> = salvo.std.core.map.Map_platform_(mutableListOf<kotlin.Pair<String, Int>>(kotlin.Pair("ada", 36), kotlin.Pair("grace", 45)), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(__handle__2_, "1. list ${salvo.std.core.list.toStr(primes, { __a0_ -> (__a0_).toString() })}")
    salvo.std.core.console.println__Str_(__handle__2_, "1. set ${salvo.std.core.set.toStr(vowels, { __a0_ -> __a0_ })} of ${salvo.std.core.set.sizePlatform_(vowels)}")
    salvo.std.core.console.println__Str_(__handle__2_, "1. map ${salvo.std.core.map.toStr(ages, { __a0_ -> __a0_ }, { __a0_ -> (__a0_).toString() }, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })}")
    val note: Note = Note(text = "still a struct literal")
    salvo.std.core.console.println__Str_(__handle__2_, "1. struct ${note.text}")
    val seen: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.set.addPlatform_(seen, "first", { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(__handle__2_, "1. empty then filled ${salvo.std.core.set.toStr(seen, { __a0_ -> __a0_ })}")
    val tally: salvo.platform.std.core.map.MutMap<String, Int> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, Int>>(kotlin.Pair("pear", 1), kotlin.Pair("apple", 2)), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.map.putPlatform_(tally, "fig", 3, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.map.putPlatform_(tally, "pear", 99, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(__handle__2_, "2. insertion order kept ${salvo.std.core.map.toStr(tally, { __a0_ -> __a0_ }, { __a0_ -> (__a0_).toString() }, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })}")
    val ranked: salvo.platform.std.core.sorted.MutSortedSet<String> = salvo.std.core.sorted.Mut_SortedSet_platform_(mutableListOf<String>("pear", "apple", "fig"), { __a0_, __a1_ -> salvo.__salvoCompare_(__a0_, __a1_) })
    salvo.std.core.console.println__Str_(__handle__2_, "2. key order ${salvo.std.core.sorted.toStr__SortedSet_(ranked, { __a0_ -> __a0_ })}")
    val smallest: String? = salvo.std.core.sorted.minPlatform_(ranked)
    if ((smallest != null)) {
        val smallest__3_: String = smallest!!
        salvo.std.core.console.println__Str_(__handle__2_, "2. min is cheap here ${smallest__3_}")
    }
    val corners: salvo.platform.std.core.set.MutSet<Point> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<Point>(), ::hash, ::eq__Point_Point_)
    salvo.std.core.set.addPlatform_(corners, Point(x = 0, y = 0), ::hash, ::eq__Point_Point_)
    val again: Boolean = salvo.std.core.set.addPlatform_(corners, Point(x = 0, y = 0), ::hash, ::eq__Point_Point_)
    salvo.std.core.console.println__Str_(__handle__2_, "3. struct key: size ${salvo.std.core.set.sizePlatform_(corners)}, second add ${again}")
    val labels: salvo.platform.std.core.map.MutMap<Point, String> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Point, String>>(), ::hash, ::eq__Point_Point_)
    salvo.std.core.map.putPlatform_(labels, Point(x = 1, y = 1), "diagonal", ::hash, ::eq__Point_Point_)
    val found: String? = salvo.std.core.map.getPlatform_(labels, Point(x = 1, y = 1), ::hash, ::eq__Point_Point_)
    if ((found != null)) {
        val found__4_: String = found!!
        salvo.std.core.console.println__Str_(__handle__2_, "3. looked up by value ${found__4_}")
    }
    val a: Point = Point(x = 1, y = 2)
    val b: Point = Point(x = 1, y = 2)
    val c: Point = Point(x = 1, y = 9)
    val same: Boolean = salvo.main.eq__Point_Point_(a, b)
    val before: Boolean = (salvo.main.cmp(a, c) < 0)
    salvo.std.core.console.println__Str_(__handle__2_, "4. equal ${same}, ordered ${before}")
    val n1: Note = Note(text = "same")
    val n2: Note = Note(text = "same")
    val notesEqual: Boolean = salvo.main.eq__Note_Note_(n1, n2)
    salvo.std.core.console.println__Str_(__handle__2_, "4. plain struct equality ${notesEqual}")
    val squares: List<Int> = salvo.std.core.list.listBy(Unit, 4, fun(__leff0_: Unit, i: Int): Int {
        return (i * i)
    })
    salvo.std.core.console.println__Str_(__handle__2_, "5. generated ${salvo.std.core.list.toStr(squares, { __a0_ -> (__a0_).toString() })}")
    val deduped: salvo.platform.std.core.set.Set<Int> = salvo.std.core.set.toSetPlatform_(primes, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(__handle__2_, "5. to_set ${salvo.std.core.set.toStr(deduped, { __a0_ -> (__a0_).toString() })}")
    val words: List<String> = salvo.std.core.list.List__T_TArray_("alpha", mutableListOf<String>("be"))
    val lengths: salvo.platform.std.core.map.Map<String, Int> = salvo.std.core.map.toMap(Unit, words, fun(__leff0_: Unit, w: String): kotlin.Pair<String, Int> {
        return kotlin.run {
            val __part__5_: Int = salvo.std.core.string.sizePlatform_(w)
            kotlin.Pair(w, __part__5_)
        }
    }, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(__handle__2_, "5. to_map with a rule ${salvo.std.core.map.toStr(lengths, { __a0_ -> __a0_ }, { __a0_ -> (__a0_).toString() }, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })}")
    val filled: List<String> = salvo.std.core.list.List__T_TArray_("ada", mutableListOf<String>("grace"))
    salvo.std.core.console.println__Str_(__handle__2_, "6. first is ${salvo.std.core.list.first__NonEmptyList_(filled)}, no optional")
    val growing: salvo.platform.std.core.list.MutList<Int> = mutableListOf<Int>()
    salvo.std.core.list.addPlatform_(growing, 7)
    salvo.std.core.console.println__Str_(__handle__2_, "6. after add, first is ${salvo.std.core.list.first__NonEmptyList_(growing)}")
    val ordered: List<Int> = salvo.std.core.list.sort(salvo.std.core.list.List__T_TArray_(40, mutableListOf<Int>(10, 30, 20)), { __a0_, __a1_ -> (__a0_).compareTo(__a1_) })
    salvo.std.core.console.println__Str_(__handle__2_, "6. sorted ${salvo.std.core.list.toStr(ordered, { __a0_ -> (__a0_).toString() })}")
    val __subject__6_: Int? = salvo.std.core.list.binarySearch(ordered, 30, { __a0_, __a1_ -> (__a0_).compareTo(__a1_) })
    if ((__subject__6_ != null)) {
        val at: Int = __subject__6_!!
        salvo.std.core.console.println__Str_(__handle__2_, "6. found 30 at ${at}")
    }
    val live: salvo.platform.std.core.list.MutList<Int> = salvo.std.core.list.mutSort(salvo.std.core.list.List__T_TArray_(10, mutableListOf<Int>(30)), { __a0_, __a1_ -> (__a0_).compareTo(__a1_) })
    salvo.std.core.list.addSorted(live, 20, { __a0_, __a1_ -> (__a0_).compareTo(__a1_) })
    salvo.std.core.list.addSorted(live, 5, { __a0_, __a1_ -> (__a0_).compareTo(__a1_) })
    salvo.std.core.console.println__Str_(__handle__2_, "6. still sorted ${salvo.std.core.list.toStr(live, { __a0_ -> (__a0_).toString() })}")
    val bylen: List<String> = salvo.std.core.list.sort(salvo.std.core.list.List__T_TArray_("alpha", mutableListOf<String>("be", "z")), ::byLen)
    salvo.std.core.console.println__Str_(__handle__2_, "6. by length ${salvo.std.core.list.toStr(bylen, { __a0_ -> __a0_ })}")
    val __subject__7_: Int? = salvo.std.core.list.binarySearch(bylen, "hi", ::byLen)
    if ((__subject__7_ != null)) {
        val atLen: Int = __subject__7_!!
        salvo.std.core.console.println__Str_(__handle__2_, "6. a two-letter word at ${atLen}")
    }
    val unique: List<Int> = salvo.std.core.set.toListPlatform_(deduped)
    salvo.std.core.console.println__Str_(__handle__2_, "6. distinct ${salvo.std.core.list.toStr(unique, { __a0_ -> (__a0_).toString() })} of ${salvo.main.countUnique(unique)}")
    val __pass__8_: salvo.std.core.set.SetIter<String> = salvo.std.core.set.iter(vowels)
    while (true) {
        val __step__9_: salvo.Union2<String, salvo.std.core.iterator.Finished> = salvo.std.core.set.next(__pass__8_)
        when {
            (__step__9_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__10_: String = ((__step__9_ as salvo.Union2.U1<*, *>).value as String)
                val v: String = __emitted__10_
                __handle__2_.print(v)
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.console.println__Str_(__handle__2_, "")
    val __pass__11_: salvo.std.core.map.MapEntriesIter<String, Int> = salvo.std.core.map.iter(ages)
    while (true) {
        val __step__12_: salvo.Union2<salvo.std.core.map.MapEntry<String, Int>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__11_)
        when {
            (__step__12_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__13_: salvo.std.core.map.MapEntry<String, Int> = ((__step__12_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<String, Int>)
                val __elem__14_: salvo.std.core.map.MapEntry<String, Int> = __emitted__13_
                val name: String = __elem__14_.key
                val age: Int = __elem__14_.value
                salvo.std.core.console.println__Str_(__handle__2_, "7. ${name} is ${age}")
            }
            else -> {
                break
            }
        }
    }
}

fun cmp(a: Point, b: Point): Int {
    val c: Int = (a.x).compareTo(b.x)
    if ((c != 0)) {
        return c
    }
    val c__1_: Int = (a.y).compareTo(b.y)
    if ((c__1_ != 0)) {
        return c__1_
    }
    return 0
}

fun hash(value: Point): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.x).hashCode().toLong())
    h = salvo.std.core.compare.mixHash(h, (value.y).hashCode().toLong())
    return h
}

fun eq__Point_Point_(a: Point, b: Point): Boolean {
    if (!(((a.x) == (b.x)))) {
        return false
    }
    if (!(((a.y) == (b.y)))) {
        return false
    }
    return true
}

fun eq__Note_Note_(a: Note, b: Note): Boolean {
    if (!(((a.text) == (b.text)))) {
        return false
    }
    return true
}

