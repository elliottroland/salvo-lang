package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(e: salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>): String {
    if ((e is salvo.Union2.U2<*, *>)) {
        val e__1_: salvo.aws.AwsError = ((e as salvo.Union2.U2<*, *>).value as salvo.aws.AwsError)
        return "${e__1_.code}: ${e__1_.message}"
    }
    val e__2_: salvo.aws.s3.S3Error = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.s3.S3Error)
    if ((e__2_.code == "NoSuchKey")) {
        return "no such key"
    }
    val e__3_: salvo.aws.s3.S3Error = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.s3.S3Error)
    return "the service refused: ${e__3_.code}"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun sizeOf(fs_: salvo.std.fs.Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): Long? {
    val info: salvo.Union2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> = fs_.metadata(path)
    return when {
        (info is salvo.Union2.U1<*, *>) -> {
            val info__1_: salvo.std.fs.FileInfo = ((info as salvo.Union2.U1<*, *>).value as salvo.std.fs.FileInfo)
            return info__1_.size
        }
        (info is salvo.Union2.U2<*, *>) -> {
            val info__2_: salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = ((info as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>)
            salvo.std.core.checked.ignore(info__2_)
            return null
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:37:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun upload(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, bucket: String, key: String, path: salvo.std.fs.path.Path, length: Long?) {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>)
        salvo.std.core.console.println__Str_(console_, "open ${salvo.std.fs.path.toStr(path)}: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(opened__1_))}")
        null
        return
    }
    val put: salvo.Union2<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.s3.__Codec_S3Error_, salvo.aws.__Codec_AwsError_)))) })
        val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
        s3_.putObject(salvo.aws.s3.PutObjectInput(acl = null, body = opened__2_, bucket = bucket, cacheControl = null, contentDisposition = null, contentEncoding = null, contentLanguage = null, contentLength = length, contentMd5 = null, contentType = null, checksumAlgorithm = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, ifMatch = null, ifNoneMatch = null, grantFullControl = null, grantRead = null, grantReadAcp = null, grantWriteAcp = null, key = key, writeOffsetBytes = null, metadata = null, serverSideEncryption = null, storageClass = null, websiteRedirectLocation = null, sseCustomerAlgorithm = null, sseCustomerKey = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, ssekmsEncryptionContext = null, bucketKeyEnabled = null, requestPayer = null, tagging = null, objectLockMode = null, objectLockRetainUntilDate = null, objectLockLegalHoldStatus = null, objectLockEventHold = null, objectLockEventHoldDurationDays = null, objectLockEventHoldDurationYears = null, expectedBucketOwner = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>
    }
    when {
        (put is salvo.Union2.U1<*, *>) -> {
            val put__3_: salvo.aws.s3.PutObjectOutput = ((put as salvo.Union2.U1<*, *>).value as salvo.aws.s3.PutObjectOutput)
            salvo.std.core.console.println__Str_(console_, "put ${key}: etag ${when {
                (put__3_.eTag != null) -> {
                    val __narrowed__4_: String = put__3_.eTag!!
                    __narrowed__4_
                }
                else -> {
                    "?"
                }
            }}")
        }
        (put is salvo.Union2.U2<*, *>) -> {
            val put__5_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>> = ((put as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "put ${key}: ${salvo.main.describe(salvo.std.core.checked.detach(put__5_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:60:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun download(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, bucket: String, key: String, path: salvo.std.fs.path.Path) {
    val got: salvo.Union2<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        s3_.getObject(salvo.aws.s3.GetObjectInput(bucket = bucket, ifMatch = null, ifModifiedSince = null, ifNoneMatch = null, ifUnmodifiedSince = null, key = key, range = null, responseCacheControl = null, responseContentDisposition = null, responseContentEncoding = null, responseContentLanguage = null, responseContentType = null, responseExpires = null, versionId = null, sseCustomerAlgorithm = null, sseCustomerKey = null, sseCustomerKeyMd5 = null, requestPayer = null, partNumber = null, expectedBucketOwner = null, checksumMode = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>
    }
    if ((got is salvo.Union2.U2<*, *>)) {
        val got__1_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>)
        salvo.std.core.console.println__Str_(console_, "get ${key}: ${salvo.main.describe(salvo.std.core.checked.detach(got__1_))}")
        null
        return
    }
    val got__2_: salvo.aws.s3.GetObjectOutput = ((got as salvo.Union2.U1<*, *>).value as salvo.aws.s3.GetObjectOutput)
    val __destructured__3_: salvo.aws.s3.GetObjectOutput = got__2_
    val body: salvo.std.stream.InStream = __destructured__3_.body
    val contentLength: Long? = __destructured__3_.contentLength
    salvo.std.core.console.println__Str_(console_, "get ${key}: ${when {
        (contentLength != null) -> {
            val contentLength__4_: Long = contentLength!!
            contentLength__4_
        }
        else -> {
            (-1L)
        }
    }} bytes")
    val target: salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> = fs_.openWrite(path)
    if ((target is salvo.Union2.U2<*, *>)) {
        val target__5_: salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = ((target as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>)
        salvo.std.core.console.println__Str_(console_, "open ${salvo.std.fs.path.toStr(path)}: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(target__5_))}")
        val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(body)
        if ((closed is salvo.Union2.U2<*, *>)) {
            val closed__6_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(closed__6_)
        }
        null
        return
    }
    val copied: salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.std.stream.__Codec_InvalidUtf8_, salvo.std.stream.__Codec_StreamFailed_)))) })
        val target__7_: salvo.std.stream.OutStream = ((target as salvo.Union2.U1<*, *>).value as salvo.std.stream.OutStream)
        salvo.std.stream.pipe(streams_, body, target__7_, r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>
    }
    when {
        (copied is salvo.Union2.U1<*, *>) -> {
            val copied__8_: Long = ((copied as salvo.Union2.U1<*, *>).value as Long)
            salvo.std.core.console.println__Str_(console_, "piped ${copied__8_} bytes into ${salvo.std.fs.path.toStr(path)}")
        }
        (copied is salvo.Union2.U2<*, *>) -> {
            val copied__9_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((copied as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.console.println__Str_(console_, "pipe: ${salvo.std.stream.toStr(salvo.std.core.checked.detach(copied__9_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:94:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun roundTrip(s3_: salvo.aws.s3.S3, fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams, key: String) {
    salvo.main.upload(s3_, fs_, console_, streams_, "notes", key, salvo.std.fs.path.path("notes.txt"), salvo.main.sizeOf(fs_, streams_, salvo.std.fs.path.path("notes.txt")))
    salvo.main.download(s3_, fs_, console_, streams_, "notes", key, salvo.std.fs.path.path("back.txt"))
    val back: salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("back.txt"))
    when {
        (back is salvo.Union2.U1<*, *>) -> {
            val back__1_: String = ((back as salvo.Union2.U1<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "back.txt: ${salvo.std.core.string.sizePlatform_(back__1_)} bytes")
            console_.print(back__1_)
        }
        (back is salvo.Union2.U2<*, *>) -> {
            val back__2_: salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = ((back as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>)
            salvo.std.core.console.println__Str_(console_, "back.txt: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(back__2_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:109:5"))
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
        val filled: salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.stream.fillFrom(__dep0_, body, buf)
        val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = __dep0_.close__InStream_(body)
        if ((closed is salvo.Union2.U2<*, *>)) {
            val closed__2_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(closed__2_)
        }
        if ((filled is salvo.Union2.U2<*, *>)) {
            val filled__3_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((filled as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.SalvoSched.replyWire(reply, salvo.Union2.U2<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U2<salvo.aws.s3.S3Error, salvo.aws.AwsError>(salvo.aws.AwsError(code = "StreamFailed", message = "${salvo.std.stream.toStr(salvo.std.core.checked.detach(filled__3_))}"))))), salvo.Union2Codec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.s3.__Codec_S3Error_, salvo.aws.__Codec_AwsError_))))
            null
            return
        }
        val data: salvo.platform.std.core.bytes.Bytes = buf
        val tag: String = "\"${salvo.std.core.bytes.sizePlatform_(data)}\""
        salvo.std.core.map.putPlatform_(objects, "${bucket}/${key}", data, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<salvo.aws.s3.PutObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.s3.PutObjectOutput(expiration = null, eTag = tag, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, serverSideEncryption = null, versionId = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, ssekmsEncryptionContext = null, bucketKeyEnabled = null, size = null, requestCharged = null))), salvo.Union2Codec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.s3.__Codec_S3Error_, salvo.aws.__Codec_AwsError_))))
    }
    override fun getObject(input: salvo.aws.s3.GetObjectInput, reply: salvo.SalvoReply) {
        val found: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(objects, "${input.bucket}/${input.key}", { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((found == null)) {
            reply.send(salvo.Union2.U2<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.s3.S3Error, salvo.aws.AwsError>(salvo.aws.s3.S3Error(code = "NoSuchKey", message = "The specified key does not exist.", status = 404, requestId = null, storageClass = null, accessTier = null))))))
            null
            return
        }
        val found__1_: salvo.platform.std.core.bytes.Bytes = found!!
        val data: salvo.platform.std.core.bytes.Bytes = found__1_
        val length: Long = (salvo.std.core.bytes.sizePlatform_(data)).toLong()
        reply.send(salvo.Union2.U1<salvo.aws.s3.GetObjectOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.s3.S3Error, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.s3.GetObjectOutput(body = __dep0_.fromBytes(data), deleteMarker = null, acceptRanges = null, expiration = null, restore = null, lastModified = null, contentLength = length, eTag = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, missingMeta = null, versionId = null, cacheControl = null, contentDisposition = null, contentEncoding = null, contentLanguage = null, contentRange = null, contentType = null, websiteRedirectLocation = null, serverSideEncryption = null, metadata = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, bucketKeyEnabled = null, storageClass = null, requestCharged = null, replicationStatus = null, partsCount = null, tagCount = null, objectLockMode = null, objectLockRetainUntilDate = null, objectLockLegalHoldStatus = null, objectLockEventHold = null, objectLockEventHoldDurationDays = null, objectLockEventHoldDurationYears = null))))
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
    val written: salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> = salvo.std.fs.writeStr(__handle__4_, __handle__5_, salvo.std.fs.path.path("notes.txt"), "hello from Salvo\nsecond line\n")
    if ((written is salvo.Union2.U2<*, *>)) {
        val written__6_: salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = ((written as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>)
        salvo.std.core.console.println__Str_(__handle__2_, "write: ${salvo.std.fs.toStr(salvo.std.core.checked.detach(written__6_))}")
        null
        return
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- FakeS3 --")
    kotlin.run {
        val __use__7_: salvo.aws.s3.FakeS3 = salvo.aws.s3.FakeS3(__handle__5_)
        val __lock___use__7__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__8_: salvo.aws.s3.S3 = salvo.aws.s3.__Mon_S3_(__use__7_, __lock___use__7__)
        val __handle__9_: salvo.aws.s3.S3Calls = salvo.aws.s3.__Mon_S3Calls_(__use__7_, __lock___use__7__)
        salvo.main.roundTrip(__handle__8_, __handle__4_, __handle__2_, __handle__5_, "greeting.txt")
        salvo.main.upload(__handle__8_, __handle__4_, __handle__2_, __handle__5_, "notes", "unsized.txt", salvo.std.fs.path.path("notes.txt"), null)
        salvo.std.core.console.println__Str_(__handle__2_, "calls: ${salvo.std.core.list.toStr(__handle__9_.calls(), { __a0_ -> __a0_ })}")
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- MemS3 --")
    kotlin.run {
        val __use__10_: MemS3 = MemS3(__handle__5_)
        val __lock___use__10__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__11_: salvo.aws.s3.S3 = salvo.aws.s3.__Mon_S3_(__use__10_, __lock___use__10__)
        salvo.main.roundTrip(__handle__11_, __handle__4_, __handle__2_, __handle__5_, "greeting.txt")
        salvo.main.download(__handle__11_, __handle__4_, __handle__2_, __handle__5_, "notes", "missing.txt", salvo.std.fs.path.path("missing.txt"))
    }
}

