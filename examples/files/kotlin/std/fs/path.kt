package salvo.std.fs.path

import salvo.*

data class Path(
    val value: String,
)

object __Codec_Path_ : salvo.WireCodec<Path> {
    override fun enc(v: Path, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): Path = Path(salvo.StrCodec.dec(inp))
}

fun path(text: String): Path {
    return Path(value = text)
}

fun toStr(p: Path): String {
    return p.value
}

fun isAbsolute(p: Path): Boolean {
    return salvo.std.core.string.startsWithPlatform_(p.value, "/")
}

fun join__Path_Str_(p: Path, child: String): Path {
    if ((salvo.std.core.string.startsWithPlatform_(child, "/") || salvo.std.core.string.isEmpty(p.value))) {
        return salvo.std.fs.path.path(child)
    }
    if (salvo.std.core.string.endsWithPlatform_(p.value, "/")) {
        return salvo.std.fs.path.path("${p.value}${child}")
    }
    return salvo.std.fs.path.path("${p.value}/${child}")
}

fun join__Path_Path_(p: Path, child: Path): Path {
    return salvo.std.fs.path.join__Path_Str_(p, child.value)
}

fun parent(p: Path): Path? {
    val text: String = salvo.std.fs.path.trimTrailingSlashes(p.value)
    val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(text, "/")
    if ((cut == null)) {
        return null
    }
    val cut__1_: kotlin.Pair<String, String> = cut!!
    val __destructured__2_: kotlin.Pair<String, String> = cut__1_
    val dir: String = __destructured__2_.first
    val _name: String = __destructured__2_.second
    if (salvo.std.core.string.isEmpty(dir)) {
        if ((salvo.std.core.string.startsWithPlatform_(text, "/") && (salvo.std.core.string.sizePlatform_(text) > 1))) {
            return salvo.std.fs.path.path("/")
        }
        return null
    }
    return salvo.std.fs.path.path(dir)
}

fun fileName(p: Path): String? {
    val text: String = salvo.std.fs.path.trimTrailingSlashes(p.value)
    val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(text, "/")
    if ((cut == null)) {
        if (salvo.std.core.string.isEmpty(text)) {
            return null
        }
        return text
    }
    val cut__1_: kotlin.Pair<String, String> = cut!!
    val __destructured__2_: kotlin.Pair<String, String> = cut__1_
    val _dir: String = __destructured__2_.first
    val name: String = __destructured__2_.second
    if (salvo.std.core.string.isEmpty(name)) {
        return null
    }
    return name
}

fun extension(p: Path): String? {
    val name: String? = salvo.std.fs.path.fileName(p)
    if ((name != null)) {
        val n: String = name!!
        val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(n, ".")
        if ((cut == null)) {
            return null
        }
        val cut__1_: kotlin.Pair<String, String> = cut!!
        val __destructured__2_: kotlin.Pair<String, String> = cut__1_
        val stem: String = __destructured__2_.first
        val ext: String = __destructured__2_.second
        if (salvo.std.core.string.isEmpty(stem)) {
            return null
        }
        return ext
    }
    return null
}

fun stem(p: Path): String? {
    val name: String? = salvo.std.fs.path.fileName(p)
    if ((name != null)) {
        val n: String = name!!
        val cut: kotlin.Pair<String, String>? = salvo.std.core.string.splitLast(n, ".")
        if ((cut == null)) {
            return n
        }
        val cut__1_: kotlin.Pair<String, String> = cut!!
        val __destructured__2_: kotlin.Pair<String, String> = cut__1_
        val stem: String = __destructured__2_.first
        val _ext: String = __destructured__2_.second
        if (salvo.std.core.string.isEmpty(stem)) {
            return n
        }
        return stem
    }
    return null
}

fun withExtension(p: Path, ext: String): Path {
    val s: String? = salvo.std.fs.path.stem(p)
    if ((s != null)) {
        val base: String = s!!
        val name: String = (if (salvo.std.core.string.isEmpty(ext)) {
            base
        } else {
            "${base}.${ext}"
        })
        val up: Path? = salvo.std.fs.path.parent(p)
        if ((up != null)) {
            val dir: Path = up!!
            return salvo.std.fs.path.join__Path_Str_(dir, name)
        }
        return salvo.std.fs.path.path(name)
    }
    return salvo.std.fs.path.path(p.value)
}

fun segments(p: Path): salvo.platform.std.core.list.MutList<String> {
    val out: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (part in salvo.platform.std.core.list.each(salvo.std.core.string.splitPlatform_(p.value, "/"))) {
        if (!(salvo.std.core.string.isEmpty(part))) {
            salvo.std.core.list.addPlatform_(out, part)
        }
    }
    return out
}

fun trimTrailingSlashes(text: String): String {
    var t: String = text
    while (true) {
        if (!(((salvo.std.core.string.sizePlatform_(t) > 1) && salvo.std.core.string.endsWithPlatform_(t, "/")))) {
            break
        }
        t = salvo.std.core.string.trimSuffixPlatform_(t, "/")
    }
    return t
}

fun hash(value: Path): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.value).hashCode().toLong())
    return h
}

fun eq(a: Path, b: Path): Boolean {
    if (!(((a.value) == (b.value)))) {
        return false
    }
    return true
}

