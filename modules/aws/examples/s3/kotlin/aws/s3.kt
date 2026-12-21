package salvo.aws.s3

data class PutObjectInput(
    val acl: String? = null,
    val body: salvo.std.stream.InStream,
    val bucket: String,
    val cacheControl: String? = null,
    val contentDisposition: String? = null,
    val contentEncoding: String? = null,
    val contentLanguage: String? = null,
    val contentLength: Long? = null,
    val contentMd5: String? = null,
    val contentType: String? = null,
    val checksumAlgorithm: String? = null,
    val checksumCrc32: String? = null,
    val checksumCrc32C: String? = null,
    val checksumCrc64Nvme: String? = null,
    val checksumSha1: String? = null,
    val checksumSha256: String? = null,
    val checksumSha512: String? = null,
    val checksumMd5: String? = null,
    val checksumXxhash64: String? = null,
    val checksumXxhash3: String? = null,
    val checksumXxhash128: String? = null,
    val ifMatch: String? = null,
    val ifNoneMatch: String? = null,
    val grantFullControl: String? = null,
    val grantRead: String? = null,
    val grantReadAcp: String? = null,
    val grantWriteAcp: String? = null,
    val key: String,
    val writeOffsetBytes: Long? = null,
    val metadata: salvo.platform.std.core.map.Map<String, String>? = null,
    val serverSideEncryption: String? = null,
    val storageClass: String? = null,
    val websiteRedirectLocation: String? = null,
    val sseCustomerAlgorithm: String? = null,
    val sseCustomerKey: String? = null,
    val sseCustomerKeyMd5: String? = null,
    val ssekmsKeyId: String? = null,
    val ssekmsEncryptionContext: String? = null,
    val bucketKeyEnabled: Boolean? = null,
    val requestPayer: String? = null,
    val tagging: String? = null,
    val objectLockMode: String? = null,
    val objectLockRetainUntilDate: salvo.std.time.Instant? = null,
    val objectLockLegalHoldStatus: String? = null,
    val objectLockEventHold: String? = null,
    val objectLockEventHoldDurationDays: Int? = null,
    val objectLockEventHoldDurationYears: Int? = null,
    val expectedBucketOwner: String? = null,
)

fun PutObjectInput_close(streams_: salvo.std.stream.Streams, value: PutObjectInput): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
    return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(streams_.inClose(value.body), "returned\u001Faws/s3:403:5\u001Faws/s3/PutObjectInput.close")
}

data class PutObjectOutput(
    val expiration: String? = null,
    val eTag: String? = null,
    val checksumCrc32: String? = null,
    val checksumCrc32C: String? = null,
    val checksumCrc64Nvme: String? = null,
    val checksumSha1: String? = null,
    val checksumSha256: String? = null,
    val checksumSha512: String? = null,
    val checksumMd5: String? = null,
    val checksumXxhash64: String? = null,
    val checksumXxhash3: String? = null,
    val checksumXxhash128: String? = null,
    val checksumType: String? = null,
    val serverSideEncryption: String? = null,
    val versionId: String? = null,
    val sseCustomerAlgorithm: String? = null,
    val sseCustomerKeyMd5: String? = null,
    val ssekmsKeyId: String? = null,
    val ssekmsEncryptionContext: String? = null,
    val bucketKeyEnabled: Boolean? = null,
    val size: Long? = null,
    val requestCharged: String? = null,
)

object __Codec_PutObjectOutput_ : salvo.WireCodec<PutObjectOutput> {
    override fun enc(v: PutObjectOutput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.expiration, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.eTag, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumCrc32, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumCrc32C, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumCrc64Nvme, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumSha1, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumSha256, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumSha512, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumMd5, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumXxhash64, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumXxhash3, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumXxhash128, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumType, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.serverSideEncryption, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.versionId, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseCustomerAlgorithm, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseCustomerKeyMd5, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.ssekmsKeyId, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.ssekmsEncryptionContext, out)
        salvo.OptCodec(salvo.BoolCodec).enc(v.bucketKeyEnabled, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.size, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.requestCharged, out)
    }
    override fun dec(inp: salvo.WireIn): PutObjectOutput = PutObjectOutput(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GetObjectInput(
    val bucket: String,
    val ifMatch: String? = null,
    val ifModifiedSince: salvo.std.time.Instant? = null,
    val ifNoneMatch: String? = null,
    val ifUnmodifiedSince: salvo.std.time.Instant? = null,
    val key: String,
    val range: String? = null,
    val responseCacheControl: String? = null,
    val responseContentDisposition: String? = null,
    val responseContentEncoding: String? = null,
    val responseContentLanguage: String? = null,
    val responseContentType: String? = null,
    val responseExpires: salvo.std.time.Instant? = null,
    val versionId: String? = null,
    val sseCustomerAlgorithm: String? = null,
    val sseCustomerKey: String? = null,
    val sseCustomerKeyMd5: String? = null,
    val requestPayer: String? = null,
    val partNumber: Int? = null,
    val expectedBucketOwner: String? = null,
    val checksumMode: String? = null,
)

object __Codec_GetObjectInput_ : salvo.WireCodec<GetObjectInput> {
    override fun enc(v: GetObjectInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.bucket, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.ifMatch, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.ifModifiedSince, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.ifNoneMatch, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.ifUnmodifiedSince, out)
        salvo.StrCodec.enc(v.key, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.range, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.responseCacheControl, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.responseContentDisposition, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.responseContentEncoding, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.responseContentLanguage, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.responseContentType, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.responseExpires, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.versionId, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseCustomerAlgorithm, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseCustomerKey, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseCustomerKeyMd5, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.requestPayer, out)
        salvo.OptCodec(salvo.IntCodec).enc(v.partNumber, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.expectedBucketOwner, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.checksumMode, out)
    }
    override fun dec(inp: salvo.WireIn): GetObjectInput = GetObjectInput(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.IntCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GetObjectOutput(
    val body: salvo.std.stream.InStream,
    val deleteMarker: Boolean? = null,
    val acceptRanges: String? = null,
    val expiration: String? = null,
    val restore: String? = null,
    val lastModified: salvo.std.time.Instant? = null,
    val contentLength: Long? = null,
    val eTag: String? = null,
    val checksumCrc32: String? = null,
    val checksumCrc32C: String? = null,
    val checksumCrc64Nvme: String? = null,
    val checksumSha1: String? = null,
    val checksumSha256: String? = null,
    val checksumSha512: String? = null,
    val checksumMd5: String? = null,
    val checksumXxhash64: String? = null,
    val checksumXxhash3: String? = null,
    val checksumXxhash128: String? = null,
    val checksumType: String? = null,
    val missingMeta: Int? = null,
    val versionId: String? = null,
    val cacheControl: String? = null,
    val contentDisposition: String? = null,
    val contentEncoding: String? = null,
    val contentLanguage: String? = null,
    val contentRange: String? = null,
    val contentType: String? = null,
    val websiteRedirectLocation: String? = null,
    val serverSideEncryption: String? = null,
    val metadata: salvo.platform.std.core.map.Map<String, String>? = null,
    val sseCustomerAlgorithm: String? = null,
    val sseCustomerKeyMd5: String? = null,
    val ssekmsKeyId: String? = null,
    val bucketKeyEnabled: Boolean? = null,
    val storageClass: String? = null,
    val requestCharged: String? = null,
    val replicationStatus: String? = null,
    val partsCount: Int? = null,
    val tagCount: Int? = null,
    val objectLockMode: String? = null,
    val objectLockRetainUntilDate: salvo.std.time.Instant? = null,
    val objectLockLegalHoldStatus: String? = null,
    val objectLockEventHold: String? = null,
    val objectLockEventHoldDurationDays: Int? = null,
    val objectLockEventHoldDurationYears: Int? = null,
)

fun GetObjectOutput_close(streams_: salvo.std.stream.Streams, value: GetObjectOutput): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
    return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(streams_.inClose(value.body), "returned\u001Faws/s3:739:5\u001Faws/s3/GetObjectOutput.close")
}

data class S3Error(
    val code: String,
    val message: String,
    val status: Int,
    val requestId: String? = null,
    val storageClass: String? = null,
    val accessTier: String? = null,
)

object __Codec_S3Error_ : salvo.WireCodec<S3Error> {
    override fun enc(v: S3Error, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.code, out)
        salvo.StrCodec.enc(v.message, out)
        salvo.IntCodec.enc(v.status, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.requestId, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.storageClass, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.accessTier, out)
    }
    override fun dec(inp: salvo.WireIn): S3Error = S3Error(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}


sealed interface S3Failure {
    val value: Any?
    data class S3Error(override val value: salvo.aws.s3.S3Error) : S3Failure
    data class AwsError(override val value: salvo.aws.AwsError) : S3Failure
}

// Factories for the host: one per arm of the union [platform-factory].
object S3Failures {
    fun s3Error(value: S3Error): S3Failure = S3Failure.S3Error(value)
    fun awsError(value: salvo.aws.AwsError): S3Failure = S3Failure.AwsError(value)
}

interface S3 {
    fun putObject(input: PutObjectInput, reply: salvo.SalvoReply)
    fun getObject(input: GetObjectInput, reply: salvo.SalvoReply)
}

class __Mon_S3_(
    private val inner: S3,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : S3 {
    override fun putObject(input: PutObjectInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.putObject(input, reply) } finally { lock.unlock() }
    }
    override fun getObject(input: GetObjectInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.getObject(input, reply) } finally { lock.unlock() }
    }
}

interface S3Calls {
    fun calls(): List<String>
}

class __Mon_S3Calls_(
    private val inner: S3Calls,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : S3Calls {
    override fun calls(): List<String> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.calls() } finally { lock.unlock() }
    }
}

class FakeS3(private val __dep0_: salvo.std.stream.Streams) : S3, S3Calls {
    var recorded: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun putObject(input: PutObjectInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "put_object")
        val unsized: Boolean = (input.contentLength == null)
        val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.aws.s3.PutObjectInput_close(__dep0_, input)
        if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
            val closedErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
            salvo.std.core.checked.ignore(closedErr)
        }
        if (unsized) {
            salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Err<PutObjectOutput, salvo.std.core.checked.Checked<S3Failure>>(salvo.std.core.checked.checked(S3Failure.AwsError(salvo.aws.AwsError(code = "MissingContentLength", message = "S3 PutObject streams its body, so the input needs content_length: the body's length in bytes")))), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_s3_S3FailureCodec())))
            null
            return
        }
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<PutObjectOutput, salvo.std.core.checked.Checked<S3Failure>>(PutObjectOutput(expiration = null, eTag = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, serverSideEncryption = null, versionId = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, ssekmsEncryptionContext = null, bucketKeyEnabled = null, size = null, requestCharged = null)), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.s3.__Codec_PutObjectOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_s3_S3FailureCodec())))
    }
    override fun getObject(input: GetObjectInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "get_object")
        reply.send(salvo.std.core.result.Result.Ok<GetObjectOutput, salvo.std.core.checked.Checked<S3Failure>>(GetObjectOutput(body = __dep0_.fromBytes(salvo.std.core.bytes.bytesOf(mutableListOf<UByte>())), deleteMarker = null, acceptRanges = null, expiration = null, restore = null, lastModified = null, contentLength = null, eTag = null, checksumCrc32 = null, checksumCrc32C = null, checksumCrc64Nvme = null, checksumSha1 = null, checksumSha256 = null, checksumSha512 = null, checksumMd5 = null, checksumXxhash64 = null, checksumXxhash3 = null, checksumXxhash128 = null, checksumType = null, missingMeta = null, versionId = null, cacheControl = null, contentDisposition = null, contentEncoding = null, contentLanguage = null, contentRange = null, contentType = null, websiteRedirectLocation = null, serverSideEncryption = null, metadata = null, sseCustomerAlgorithm = null, sseCustomerKeyMd5 = null, ssekmsKeyId = null, bucketKeyEnabled = null, storageClass = null, requestCharged = null, replicationStatus = null, partsCount = null, tagCount = null, objectLockMode = null, objectLockRetainUntilDate = null, objectLockLegalHoldStatus = null, objectLockEventHold = null, objectLockEventHoldDurationDays = null, objectLockEventHoldDurationYears = null)))
    }
    override fun calls(): List<String> {
        return recorded.toMutableList()
    }
}

