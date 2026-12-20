package salvo.std.fs.restricted

fun fsResolve(root: String, path: String): String? {
    if (salvo.std.core.string.startsWithPlatform_(path, "/")) {
        return null
    }
    val segs: salvo.platform.std.core.list.MutList<String> = salvo.std.core.string.splitPlatform_(path, "/")
    val kept: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    var skip: Int = 0
    var i: Int = (salvo.std.core.list.sizePlatform_(segs) - 1)
    while (true) {
        if (!((i >= 0))) {
            break
        }
        val seg: String = kotlin.run {
            val __pick1_: String? = salvo.std.core.list.List_get_platform_(segs, i)
            when {
                (__pick1_ != null) -> {
                    val __kept1_: String = __pick1_!!
                    __kept1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/fs/restricted:78:35")
                }
            }
        }
        if (((seg) == (".."))) {
            skip = (skip + 1)
        } else {
            if (((salvo.std.core.string.sizePlatform_(seg) == 0) || ((seg) == (".")))) {
            } else {
                if ((skip > 0)) {
                    skip = (skip - 1)
                } else {
                    salvo.std.core.list.addPlatform_(kept, seg)
                }
            }
        }
        i = (i - 1)
    }
    if ((skip > 0)) {
        return null
    }
    val parts: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    var j: Int = (salvo.std.core.list.sizePlatform_(kept) - 1)
    while (true) {
        if (!((j >= 0))) {
            break
        }
        salvo.std.core.list.addPlatform_(parts, kotlin.run {
            val __pick2_: String? = salvo.std.core.list.List_get_platform_(kept, j)
            when {
                (__pick2_ != null) -> {
                    val __kept2_: String = __pick2_!!
                    __kept2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/fs/restricted:101:40")
                }
            }
        })
        j = (j - 1)
    }
    val rel: String = salvo.std.core.string.joinPlatform_(parts, "/")
    if ((salvo.std.core.string.sizePlatform_(rel) == 0)) {
        return root
    }
    return "${root}/${rel}"
}

fun fsEscaped(path: String): salvo.std.core.checked.Checked<salvo.std.fs.FsError> {
    return salvo.std.core.checked.checked(salvo.std.fs.FsError.PathEscapes(salvo.std.fs.PathEscapes(path = path)))
}

class RestrictedFs(private val root: salvo.std.fs.path.Path, private val __dep0_: salvo.std.fs.Fs, private val __dep1_: salvo.std.stream.Streams) : salvo.std.fs.Fs {
    override fun openRead(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome: String = real!!
        return __dep0_.openRead(salvo.std.fs.path.Path(value = realSome))
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome2: String = real!!
        return __dep0_.openReadAt(salvo.std.fs.path.Path(value = realSome2), offset)
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome3: String = real!!
        return __dep0_.openWrite(salvo.std.fs.path.Path(value = realSome3))
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome4: String = real!!
        return __dep0_.openAppend(salvo.std.fs.path.Path(value = realSome4))
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return false
        }
        val realSome5: String = real!!
        return __dep0_.exists(salvo.std.fs.path.Path(value = realSome5))
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome6: String = real!!
        return __dep0_.metadata(salvo.std.fs.path.Path(value = realSome6))
    }
    override fun listDir(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome7: String = real!!
        return __dep0_.listDir(salvo.std.fs.path.Path(value = realSome7))
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome8: String = real!!
        return __dep0_.createDirs(salvo.std.fs.path.Path(value = realSome8))
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(pathText))
        }
        val realSome9: String = real!!
        return __dep0_.delete(salvo.std.fs.path.Path(value = realSome9))
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val realFrom: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), fromText)
        if ((realFrom == null)) {
            return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(fromText))
        }
        val realTo: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), toText)
        if ((realTo == null)) {
            return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.restricted.fsEscaped(toText))
        }
        val realFromSome: String = realFrom!!
        val realToSome: String = realTo!!
        return __dep0_.renamePath(salvo.std.fs.path.Path(value = realFromSome), salvo.std.fs.path.Path(value = realToSome))
    }
}

