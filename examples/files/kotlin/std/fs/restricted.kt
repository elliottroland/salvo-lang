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
            val __pick1_: String? = salvo.std.core.list.getPlatform_(segs, i)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: String = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.fs.restricted:78:35")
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
            val __pick2_: String? = salvo.std.core.list.getPlatform_(kept, j)
            when {
                (__pick2_ != null) -> {
                    val __pick2__2_: String = __pick2_!!
                    __pick2__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.fs.restricted:101:40")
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

fun fsEscaped(path: String): salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
    return salvo.std.core.checked.checked(salvo.Union7.U5<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.PathEscapes(path = path)))
}

class RestrictedFs(private val root: salvo.std.fs.path.Path, private val __dep0_: salvo.std.fs.Fs, private val __dep1_: salvo.std.stream.Streams) : salvo.std.fs.Fs {
    override fun openRead(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.openRead(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.openReadAt(salvo.std.fs.path.Path(value = real__1_), offset)
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.openWrite(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.openAppend(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return false
        }
        val real__1_: String = real!!
        return __dep0_.exists(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.metadata(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun listDir(path: salvo.std.fs.path.Path): salvo.Union2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.listDir(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.createDirs(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val real: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), pathText)
        if ((real == null)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(pathText)))
        }
        val real__1_: String = real!!
        return __dep0_.delete(salvo.std.fs.path.Path(value = real__1_))
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val realFrom: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), fromText)
        if ((realFrom == null)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(fromText)))
        }
        val realTo: String? = salvo.std.fs.restricted.fsResolve(salvo.std.fs.path.toStr(root), toText)
        if ((realTo == null)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.fs.restricted.fsEscaped(toText)))
        }
        val realFrom__1_: String = realFrom!!
        val realTo__2_: String = realTo!!
        return __dep0_.renamePath(salvo.std.fs.path.Path(value = realFrom__1_), salvo.std.fs.path.Path(value = realTo__2_))
    }
}

