package salvo.aws.sqs

data class CreateQueueInput(
    val queueName: String,
    val attributes: salvo.platform.std.core.map.Map<String, String>? = null,
    val tags: salvo.platform.std.core.map.Map<String, String>? = null,
)

data class CreateQueueOutput(
    val queueUrl: String? = null,
)

object __Codec_CreateQueueOutput_ : salvo.WireCodec<CreateQueueOutput> {
    override fun enc(v: CreateQueueOutput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.queueUrl, out)
    }
    override fun dec(inp: salvo.WireIn): CreateQueueOutput = CreateQueueOutput(salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GetQueueUrlInput(
    val queueName: String,
    val queueOwnerAwsAccountId: String? = null,
)

object __Codec_GetQueueUrlInput_ : salvo.WireCodec<GetQueueUrlInput> {
    override fun enc(v: GetQueueUrlInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.queueName, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.queueOwnerAwsAccountId, out)
    }
    override fun dec(inp: salvo.WireIn): GetQueueUrlInput = GetQueueUrlInput(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GetQueueUrlOutput(
    val queueUrl: String? = null,
)

object __Codec_GetQueueUrlOutput_ : salvo.WireCodec<GetQueueUrlOutput> {
    override fun enc(v: GetQueueUrlOutput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.queueUrl, out)
    }
    override fun dec(inp: salvo.WireIn): GetQueueUrlOutput = GetQueueUrlOutput(salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class SendMessageInput(
    val queueUrl: String,
    val messageBody: String,
    val delaySeconds: Int? = null,
    val messageAttributes: salvo.platform.std.core.map.Map<String, MessageAttributeValue>? = null,
    val messageSystemAttributes: salvo.platform.std.core.map.Map<String, MessageSystemAttributeValue>? = null,
    val messageDeduplicationId: String? = null,
    val messageGroupId: String? = null,
)

data class MessageAttributeValue(
    val stringValue: String? = null,
    val binaryValue: salvo.platform.std.core.bytes.Bytes? = null,
    val stringListValues: List<String>? = null,
    val binaryListValues: List<salvo.platform.std.core.bytes.Bytes>? = null,
    val dataType: String,
)

object __Codec_MessageAttributeValue_ : salvo.WireCodec<MessageAttributeValue> {
    override fun enc(v: MessageAttributeValue, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.stringValue, out)
        salvo.OptCodec(salvo.BytesCodec).enc(v.binaryValue, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.stringListValues, out)
        salvo.OptCodec(salvo.ListCodec(salvo.BytesCodec)).enc(v.binaryListValues, out)
        salvo.StrCodec.enc(v.dataType, out)
    }
    override fun dec(inp: salvo.WireIn): MessageAttributeValue = MessageAttributeValue(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BytesCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.BytesCodec)).dec(inp), salvo.StrCodec.dec(inp))
}

data class MessageSystemAttributeValue(
    val stringValue: String? = null,
    val binaryValue: salvo.platform.std.core.bytes.Bytes? = null,
    val stringListValues: List<String>? = null,
    val binaryListValues: List<salvo.platform.std.core.bytes.Bytes>? = null,
    val dataType: String,
)

object __Codec_MessageSystemAttributeValue_ : salvo.WireCodec<MessageSystemAttributeValue> {
    override fun enc(v: MessageSystemAttributeValue, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.stringValue, out)
        salvo.OptCodec(salvo.BytesCodec).enc(v.binaryValue, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.stringListValues, out)
        salvo.OptCodec(salvo.ListCodec(salvo.BytesCodec)).enc(v.binaryListValues, out)
        salvo.StrCodec.enc(v.dataType, out)
    }
    override fun dec(inp: salvo.WireIn): MessageSystemAttributeValue = MessageSystemAttributeValue(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BytesCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.BytesCodec)).dec(inp), salvo.StrCodec.dec(inp))
}

data class SendMessageOutput(
    val md5OfMessageBody: String? = null,
    val md5OfMessageAttributes: String? = null,
    val md5OfMessageSystemAttributes: String? = null,
    val messageId: String? = null,
    val sequenceNumber: String? = null,
)

object __Codec_SendMessageOutput_ : salvo.WireCodec<SendMessageOutput> {
    override fun enc(v: SendMessageOutput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.md5OfMessageBody, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.md5OfMessageAttributes, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.md5OfMessageSystemAttributes, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.messageId, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sequenceNumber, out)
    }
    override fun dec(inp: salvo.WireIn): SendMessageOutput = SendMessageOutput(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ReceiveMessageInput(
    val queueUrl: String,
    val attributeNames: List<String>? = null,
    val messageSystemAttributeNames: List<String>? = null,
    val messageAttributeNames: List<String>? = null,
    val maxNumberOfMessages: Int? = null,
    val visibilityTimeout: Int? = null,
    val waitTimeSeconds: Int? = null,
    val receiveRequestAttemptId: String? = null,
)

object __Codec_ReceiveMessageInput_ : salvo.WireCodec<ReceiveMessageInput> {
    override fun enc(v: ReceiveMessageInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.queueUrl, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.attributeNames, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.messageSystemAttributeNames, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.messageAttributeNames, out)
        salvo.OptCodec(salvo.IntCodec).enc(v.maxNumberOfMessages, out)
        salvo.OptCodec(salvo.IntCodec).enc(v.visibilityTimeout, out)
        salvo.OptCodec(salvo.IntCodec).enc(v.waitTimeSeconds, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.receiveRequestAttemptId, out)
    }
    override fun dec(inp: salvo.WireIn): ReceiveMessageInput = ReceiveMessageInput(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp), salvo.OptCodec(salvo.IntCodec).dec(inp), salvo.OptCodec(salvo.IntCodec).dec(inp), salvo.OptCodec(salvo.IntCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ReceiveMessageOutput(
    val messages: List<Message>? = null,
)

data class Message(
    val messageId: String? = null,
    val receiptHandle: String? = null,
    val md5OfBody: String? = null,
    val body: String? = null,
    val attributes: salvo.platform.std.core.map.Map<String, String>? = null,
    val md5OfMessageAttributes: String? = null,
    val messageAttributes: salvo.platform.std.core.map.Map<String, MessageAttributeValue>? = null,
)

data class DeleteMessageInput(
    val queueUrl: String,
    val receiptHandle: String,
)

object __Codec_DeleteMessageInput_ : salvo.WireCodec<DeleteMessageInput> {
    override fun enc(v: DeleteMessageInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.queueUrl, out)
        salvo.StrCodec.enc(v.receiptHandle, out)
    }
    override fun dec(inp: salvo.WireIn): DeleteMessageInput = DeleteMessageInput(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class DeleteQueueInput(
    val queueUrl: String,
)

object __Codec_DeleteQueueInput_ : salvo.WireCodec<DeleteQueueInput> {
    override fun enc(v: DeleteQueueInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.queueUrl, out)
    }
    override fun dec(inp: salvo.WireIn): DeleteQueueInput = DeleteQueueInput(salvo.StrCodec.dec(inp))
}

data class SqsError(
    val code: String,
    val message: String,
    val status: Int,
    val requestId: String? = null,
)

object __Codec_SqsError_ : salvo.WireCodec<SqsError> {
    override fun enc(v: SqsError, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.code, out)
        salvo.StrCodec.enc(v.message, out)
        salvo.IntCodec.enc(v.status, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.requestId, out)
    }
    override fun dec(inp: salvo.WireIn): SqsError = SqsError(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}


// Factories for the host: one per arm of the union [platform-factory].
object SqsFailures {
    fun sqsError(value: SqsError): salvo.Union2<SqsError, salvo.aws.AwsError> = salvo.Union2.U1(value)
    fun awsError(value: salvo.aws.AwsError): salvo.Union2<SqsError, salvo.aws.AwsError> = salvo.Union2.U2(value)
}

interface Sqs {
    fun createQueue(input: CreateQueueInput, reply: salvo.SalvoReply)
    fun getQueueUrl(input: GetQueueUrlInput, reply: salvo.SalvoReply)
    fun sendMessage(input: SendMessageInput, reply: salvo.SalvoReply)
    fun receiveMessage(input: ReceiveMessageInput, reply: salvo.SalvoReply)
    fun deleteMessage(input: DeleteMessageInput, reply: salvo.SalvoReply)
    fun deleteQueue(input: DeleteQueueInput, reply: salvo.SalvoReply)
}

class __Mon_Sqs_(
    private val inner: Sqs,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Sqs {
    override fun createQueue(input: CreateQueueInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.createQueue(input, reply) } finally { lock.unlock() }
    }
    override fun getQueueUrl(input: GetQueueUrlInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.getQueueUrl(input, reply) } finally { lock.unlock() }
    }
    override fun sendMessage(input: SendMessageInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.sendMessage(input, reply) } finally { lock.unlock() }
    }
    override fun receiveMessage(input: ReceiveMessageInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.receiveMessage(input, reply) } finally { lock.unlock() }
    }
    override fun deleteMessage(input: DeleteMessageInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.deleteMessage(input, reply) } finally { lock.unlock() }
    }
    override fun deleteQueue(input: DeleteQueueInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.deleteQueue(input, reply) } finally { lock.unlock() }
    }
}

interface SqsCalls {
    fun calls(): List<String>
}

class __Mon_SqsCalls_(
    private val inner: SqsCalls,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : SqsCalls {
    override fun calls(): List<String> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.calls() } finally { lock.unlock() }
    }
}

class FakeSqs : Sqs, SqsCalls {
    var recorded: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    override fun createQueue(input: CreateQueueInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "create_queue")
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<CreateQueueOutput, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(CreateQueueOutput(queueUrl = null))), salvo.Union2Codec(__Codec_CreateQueueOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun getQueueUrl(input: GetQueueUrlInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "get_queue_url")
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(GetQueueUrlOutput(queueUrl = null))), salvo.Union2Codec(__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun sendMessage(input: SendMessageInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "send_message")
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<SendMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(SendMessageOutput(md5OfMessageBody = null, md5OfMessageAttributes = null, md5OfMessageSystemAttributes = null, messageId = null, sequenceNumber = null))), salvo.Union2Codec(__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun receiveMessage(input: ReceiveMessageInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "receive_message")
        reply.send(salvo.Union2.U1<ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(ReceiveMessageOutput(messages = null))))
    }
    override fun deleteMessage(input: DeleteMessageInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "delete_message")
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(Unit)), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun deleteQueue(input: DeleteQueueInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "delete_queue")
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(Unit)), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun calls(): List<String> {
        return recorded.toMutableList()
    }
}

