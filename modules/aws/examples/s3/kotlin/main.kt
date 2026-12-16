package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(e: salvo.aws.s3.S3Failure): String {
    return when {
        (e is salvo.aws.s3.S3Failure.AwsError) -> {
            val eAwserror: salvo.aws.AwsError = ((e as salvo.aws.s3.S3Failure.AwsError).value as salvo.aws.AwsError)
            return "${eAwserror.code}: ${eAwserror.message}"
        }
        (e is salvo.aws.s3.S3Failure.S3Error) -> {
            val eS3error: salvo.aws.s3.S3Error = ((e as salvo.aws.s3.S3Failure.S3Error).value as salvo.aws.s3.S3Error)
            if ((eS3error.code == "NoSuchKey")) {
                return "no such key"
            }
            return "the service refused: ${eS3error.code}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:24:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun sizeOf(fs_: salvo.std.fs.Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): Long? {
    val info: salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.metadata(path)
    return when {
        (info is salvo.std.core.result.Result.Ok<*, *>) -> {
            val infoOk: salvo.std.fs.FileInfo = ((info as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.fs.FileInfo)
            return infoOk.size
        }
        (info is salvo.std.core.result.Result.Err<*, *>) -> {
            val infoErr: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((info as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.checked.ignore(infoErr)
            return null
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:41:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun upload(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, bucket: String, key: String, path: salvo.std.fs.path.Path, length: Long?) {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openRead(path)
    when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val openedErr: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "open ${salvo.std.fs.path.toStr(path)}: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(openedErr))}")
            null
            return
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val put: salvo.std.core.result.Result<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>> = kotlin.run {
                val (r, __wid_) = salvo.SalvoSched.waiter()
                salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_s3_S3FailureCodec()))) })
                s3_.putObject(salvo.aws.s3.PutObjectInput(acl = null, body = openedOk, bucket = bucket, cacheControl = null, contentDisposition = null, contentEncoding = null, contentLanguage = null, contentLength = length, contentMd5 = null, contentType = null, checksumAlgorithm = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, ifMatch = null, ifNoneMatch = null, grantFullControl = null, grantRead = null, grantReadAcp = null, grantWriteAcp = null, key = key, writeOffsetBytes = null, metadata = null, serverSideEncryption = null, storageClass = null, websiteRedirectLocation = null, sseCustomerAlgorithm = null, sseCustomerKey = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, ssekmsEncryptionContext = null, bucketKeyEnabled = null, requestPayer = null, tagging = null, objectLockMode = null, objectLockRetainUntilDate = null, objectLockLegalHoldStatus = null, objectLockEventHold = null, objectLockEventHoldDurationDays = null, objectLockEventHoldDurationYears = null, expectedBucketOwner = null), r)
                salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>
            }
            when {
                (put is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val putOk: salvo.aws.s3.PutObjectOutput = ((put as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.s3.PutObjectOutput)
                    salvo.std.core.console.println__Str_(console_, "put ${key}: etag ${when {
                        (putOk.eTag != null) -> {
                            val __narrowed__1_: String = putOk.eTag!!
                            __narrowed__1_
                        }
                        else -> {
                            "?"
                        }
                    }}")
                }
                (put is salvo.std.core.result.Result.Err<*, *>) -> {
                    val putErr: salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure> = ((put as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>)
                    salvo.std.core.console.println__Str_(console_, "put ${key}: ${salvo.main.describe(salvo.std.core.checked.detach(putErr))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:69:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:57:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun download(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, bucket: String, key: String, path: salvo.std.fs.path.Path) {
    val got: salvo.std.core.result.Result<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        s3_.getObject(salvo.aws.s3.GetObjectInput(bucket = bucket, ifMatch = null, ifModifiedSince = null, ifNoneMatch = null, ifUnmodifiedSince = null, key = key, range = null, responseCacheControl = null, responseContentDisposition = null, responseContentEncoding = null, responseContentLanguage = null, responseContentType = null, responseExpires = null, versionId = null, sseCustomerAlgorithm = null, sseCustomerKey = null, sseCustomerKeyMd5 = null, requestPayer = null, partNumber = null, expectedBucketOwner = null, checksumMode = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>
    }
    when {
        (got is salvo.std.core.result.Result.Err<*, *>) -> {
            val gotErr: salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>)
            salvo.std.core.console.println__Str_(console_, "get ${key}: ${salvo.main.describe(salvo.std.core.checked.detach(gotErr))}")
            null
            return
        }
        (got is salvo.std.core.result.Result.Ok<*, *>) -> {
            val gotOk: salvo.aws.s3.GetObjectOutput = ((got as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.s3.GetObjectOutput)
            val __destructured__1_: salvo.aws.s3.GetObjectOutput = gotOk
            val body: salvo.std.stream.InStream = __destructured__1_.body
            val contentLength: Long? = __destructured__1_.contentLength
            salvo.std.core.console.println__Str_(console_, "get ${key}: ${when {
                (contentLength != null) -> {
                    val contentLength__2_: Long = contentLength!!
                    contentLength__2_
                }
                else -> {
                    (-1L)
                }
            }} bytes")
            val target: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openWrite(path)
            when {
                (target is salvo.std.core.result.Result.Err<*, *>) -> {
                    val targetErr: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((target as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
                    salvo.std.core.console.println__Str_(console_, "open ${salvo.std.fs.path.toStr(path)}: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(targetErr))}")
                    val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(body)
                    if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                        val closedErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        salvo.std.core.checked.ignore(closedErr)
                    }
                    null
                    return
                }
                (target is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val targetOk: salvo.std.stream.OutStream = ((target as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
                    val copied: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = kotlin.run {
                        val (r, __wid_) = salvo.SalvoSched.waiter()
                        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_std_stream_StreamErrorCodec()))) })
                        salvo.std.stream.pipe(streams_, body, targetOk, r)
                        salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>
                    }
                    when {
                        (copied is salvo.std.core.result.Result.Ok<*, *>) -> {
                            val copiedOk: Long = ((copied as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                            salvo.std.core.console.println__Str_(console_, "piped ${copiedOk} bytes into ${salvo.std.fs.path.toStr(path)}")
                        }
                        (copied is salvo.std.core.result.Result.Err<*, *>) -> {
                            val copiedErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((copied as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                            salvo.std.core.console.println__Str_(console_, "pipe: ${salvo.std.stream.toStr(salvo.std.core.checked.detach(copiedErr))}")
                        }
                        else -> {
                            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:109:21"))
                        }
                    }
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:96:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:87:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun roundTrip(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, key: String) {
    salvo.main.upload(s3_, fs_, console_, streams_, "notes", key, salvo.std.fs.path.path("notes.txt"), salvo.main.sizeOf(fs_, streams_, salvo.std.fs.path.path("notes.txt")))
    salvo.main.download(s3_, fs_, console_, streams_, "notes", key, salvo.std.fs.path.path("back.txt"))
    val back: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("back.txt"))
    when {
        (back is salvo.std.core.result.Result.Ok<*, *>) -> {
            val backOk: String = ((back as salvo.std.core.result.Result.Ok<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "back.txt: ${salvo.std.core.string.sizePlatform_(backOk)} bytes")
            console_.print(backOk)
        }
        (back is salvo.std.core.result.Result.Err<*, *>) -> {
            val backErr: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((back as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "back.txt: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(backErr))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:128:5"))
        }
    }
}

class MemS3(private val __dep0_: salvo.std.stream.Streams) : salvo.aws.s3.S3 {
    var objects: salvo.platform.std.core.map.MutMap<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, salvo.platform.std.core.bytes.Bytes>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun putObject(input: salvo.aws.s3.PutObjectInput, reply: salvo.SalvoReply) {
        val __destructured__1_: salvo.aws.s3.PutObjectInput = input
        val bucket: String = __destructured__1_.bucket
        val key: String = __destructured__1_.key
        val body: salvo.std.stream.InStream = __destructured__1_.body
        val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
        val filled: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.fillFrom(__dep0_, body, buf)
        val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = __dep0_.close__InStream_(body)
        if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
            val closedErr2: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
            salvo.std.core.checked.ignore(closedErr2)
        }
        if ((filled is salvo.std.core.result.Result.Err<*, *>)) {
            val filledErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((filled as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
            salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Err<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>(salvo.std.core.checked.checked(salvo.aws.s3.S3Failure.AwsError(salvo.aws.AwsError(code = "StreamFailed", message = "${salvo.std.stream.toStr(salvo.std.core.checked.detach(filledErr))}")))), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_s3_S3FailureCodec())))
            null
            return
        }
        val data: salvo.platform.std.core.bytes.Bytes = buf
        val tag: String = "\"${salvo.std.core.bytes.sizePlatform_(data)}\""
        salvo.std.core.map.putPlatform_(objects, "${bucket}/${key}", data, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>(salvo.aws.s3.PutObjectOutput(expiration = null, eTag = tag, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, serverSideEncryption = null, versionId = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, ssekmsEncryptionContext = null, bucketKeyEnabled = null, size = null, requestCharged = null)), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_s3_S3FailureCodec())))
    }
    override fun getObject(input: salvo.aws.s3.GetObjectInput, reply: salvo.SalvoReply) {
        val found: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(objects, "${input.bucket}/${input.key}", { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((found == null)) {
            reply.send(salvo.std.core.result.Result.Err<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>(salvo.std.core.checked.checked(salvo.aws.s3.S3Failure.S3Error(salvo.aws.s3.S3Error(code = "NoSuchKey", message = "The specified key does not exist.", status = 404, requestId = null, storageClass = null, accessTier = null)))))
            null
            return
        }
        val found__1_: salvo.platform.std.core.bytes.Bytes = found!!
        val data: salvo.platform.std.core.bytes.Bytes = found__1_
        val length: Long = (salvo.std.core.bytes.sizePlatform_(data)).toLong()
        reply.send(salvo.std.core.result.Result.Ok<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.aws.s3.S3Failure>>(salvo.aws.s3.GetObjectOutput(body = __dep0_.fromBytes(data), deleteMarker = null, acceptRanges = null, expiration = null, restore = null, lastModified = null, contentLength = length, eTag = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, missingMeta = null, versionId = null, cacheControl = null, contentDisposition = null, contentEncoding = null, contentLanguage = null, contentRange = null, contentType = null, websiteRedirectLocation = null, serverSideEncryption = null, metadata = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, bucketKeyEnabled = null, storageClass = null, requestCharged = null, replicationStatus = null, partsCount = null, tagCount = null, objectLockMode = null, objectLockRetainUntilDate = null, objectLockLegalHoldStatus = null, objectLockEventHold = null, objectLockEventHoldDurationDays = null, objectLockEventHoldDurationYears = null)))
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_), kotlin.Pair("Timer", salvo.std.time.__PROTO_Timer_), kotlin.Pair("TimerCtl", salvo.std.time.__PROTO_TimerCtl_), kotlin.Pair("Wheel", salvo.std.runtime.timers.__PROTO_Wheel_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val __use__3_: salvo.std.fs.mem.MemFs = salvo.std.fs.mem.MemFs()
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: salvo.std.fs.Fs = salvo.std.fs.__Mon_Fs_(__use__3_, __lock___use__3__)
    val __handle__5_: salvo.std.stream.Streams = salvo.std.stream.__Mon_Streams_(__use__3_, __lock___use__3__)
    val written: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.writeStr(__handle__4_, __handle__5_, salvo.std.fs.path.path("notes.txt"), "hello from Salvo\nsecond line\n")
    if ((written is salvo.std.core.result.Result.Err<*, *>)) {
        val writtenErr: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((written as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
        salvo.std.core.console.println__Str_(__handle__2_, "write: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(writtenErr))}")
        null
        return
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- FakeS3 --")
    kotlin.run {
        val __use__6_: salvo.aws.s3.FakeS3 = salvo.aws.s3.FakeS3(__handle__5_)
        val __lock___use__6__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__7_: salvo.aws.s3.S3 = salvo.aws.s3.__Mon_S3_(__use__6_, __lock___use__6__)
        val __handle__8_: salvo.aws.s3.S3Calls = salvo.aws.s3.__Mon_S3Calls_(__use__6_, __lock___use__6__)
        salvo.main.roundTrip(__handle__7_, __handle__4_, __handle__2_, __handle__5_, "greeting.txt")
        salvo.main.upload(__handle__7_, __handle__4_, __handle__2_, __handle__5_, "notes", "unsized.txt", salvo.std.fs.path.path("notes.txt"), null)
        salvo.std.core.console.println__Str_(__handle__2_, "calls: ${salvo.std.core.list.toStr(__handle__8_.calls(), { __a0_ -> __a0_ })}")
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- MemS3 --")
    kotlin.run {
        val __use__9_: MemS3 = MemS3(__handle__5_)
        val __lock___use__9__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__10_: salvo.aws.s3.S3 = salvo.aws.s3.__Mon_S3_(__use__9_, __lock___use__9__)
        salvo.main.roundTrip(__handle__10_, __handle__4_, __handle__2_, __handle__5_, "greeting.txt")
        salvo.main.download(__handle__10_, __handle__4_, __handle__2_, __handle__5_, "notes", "missing.txt", salvo.std.fs.path.path("missing.txt"))
    }
}

