// Host implementation of the platform declarations of Salvo module `fs.host`.
//
// Generated once by `salvo platform generate`; the compiler never writes
// this file again — it is yours. Nothing here is checked by Salvo: the
// Kotlin compiler checks it, against the interfaces the backend generates
// from the `platform handler` declarations.
package salvo.platform.std.fs.host

import salvo.*
import salvo.std.fs.*
import salvo.std.fs.host.*
import salvo.std.core.result.Result

import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.Paths
import java.nio.file.StandardCopyOption

/**
 * The droppable failure kinds, as the generated union (`fs.FsError`; its
 * `Streaming` arm is never the host's to report — a stream failure surfaces
 * through `stream.host`).
 */
private typealias Kind = FsError

private fun notFound(path: String): Kind = FsError.NotFound(NotFound(path))
private fun permissionDenied(path: String): Kind = FsError.PermissionDenied(PermissionDenied(path))
private fun alreadyExists(path: String): Kind = FsError.AlreadyExists(AlreadyExists(path))
private fun notADirectory(path: String): Kind = FsError.NotADirectory(NotADirectory(path))
private fun ioError(path: String, message: String): Kind = FsError.IoError(IoError(path, message))

/**
 * The one place a JVM exception becomes a Salvo kind. The JVM reports a
 * missing file, an unreadable one and a non-directory parent as the same
 * `FileNotFoundException`, so the file itself is asked which it was — that
 * is what keeps the kinds identical to the Rust backend's.
 */
private fun kindOf(path: String, e: Exception): Kind {
    when (e) {
        is java.nio.file.NoSuchFileException -> return notFound(path)
        is java.nio.file.FileAlreadyExistsException -> return alreadyExists(path)
        is java.nio.file.NotDirectoryException -> return notADirectory(path)
        is java.nio.file.AccessDeniedException -> return permissionDenied(path)
        else -> {}
    }
    val file = File(path)
    if (e is java.io.FileNotFoundException) {
        if (!file.exists()) {
            val parent = file.parentFile
            if (parent != null && parent.exists() && !parent.isDirectory) {
                return notADirectory(path)
            }
            return notFound(path)
        }
        if (file.isDirectory) return notADirectory(path)
        return permissionDenied(path)
    }
    return ioError(path, e.message ?: e.toString())
}

// `platform handler HostRawFs` — the compiler SERIALIZES this instance: every
// member runs under one `synchronized` monitor on both backends, so the plain
// hash maps below are fine. If the host ever synchronizes internally and wants
// to run concurrently, declare it `threadsafe platform handler` in Salvo
// [platform-threadsafe]. Reviewed 2026-09-26: an open-file table keyed by
// handle is inherently one-writer state, so undeclared is the right call.
// `platform handler HostRawFs` holds nothing of its own now: what it opens goes
// into the runtime's stream table [stream-table], where `stream.host`'s
// `HostRawStreams` reads it.
class HostRawFs : RawFsPlatform {
    override fun rawOpenRead(path: String): Result<Long, Kind> {
        return try {
            Result.Ok(SalvoStreams.registerIn(path, BufferedInputStream(FileInputStream(path)), 0))
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawOpenReadAt(path: String, offset: Long): Result<Long, Kind> {
        return try {
            val input = FileInputStream(path)
            input.channel.position(if (offset < 0) 0 else offset)
            Result.Ok(SalvoStreams.registerIn(path, BufferedInputStream(input), if (offset < 0) 0 else offset))
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawOpenWrite(path: String): Result<Long, Kind> {
        return try {
            Result.Ok(SalvoStreams.registerOut(path, BufferedOutputStream(FileOutputStream(path, false)), 0))
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawOpenAppend(path: String): Result<Long, Kind> {
        return try {
            val existing = File(path).let { if (it.exists()) it.length() else 0L }
            Result.Ok(SalvoStreams.registerOut(path, BufferedOutputStream(FileOutputStream(path, true)), existing))
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawExists(path: String): Boolean = File(path).exists()

    override fun rawMetadata(path: String): Result<FileInfo, Kind> {
        val file = File(path)
        if (!file.exists()) return Result.Err(notFound(path))
        return Result.Ok(FileInfo(file.length(), file.isDirectory))
    }

    override fun rawListDir(path: String): Result<List<String>, Kind> {
        val file = File(path)
        if (!file.exists()) return Result.Err(notFound(path))
        if (!file.isDirectory) return Result.Err(notADirectory(path))
        val names = file.list() ?: return Result.Err(permissionDenied(path))
        // Directory order is the host's; sorting makes the two backends agree.
        return Result.Ok(names.sorted())
    }

    override fun rawCreateDirs(path: String): Result<Unit, Kind> {
        return try {
            Files.createDirectories(Paths.get(path))
            Result.Ok(Unit)
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawDelete(path: String): Result<Unit, Kind> {
        return try {
            Files.delete(Paths.get(path))
            Result.Ok(Unit)
        } catch (e: Exception) {
            Result.Err(kindOf(path, e))
        }
    }

    override fun rawRenamePath(from: String, to: String): Result<Unit, Kind> {
        return try {
            Files.move(Paths.get(from), Paths.get(to), StandardCopyOption.REPLACE_EXISTING)
            Result.Ok(Unit)
        } catch (e: Exception) {
            Result.Err(kindOf(from, e))
        }
    }
}
