package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(e: salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>): String {
    if ((e is salvo.Union2.U2<*, *>)) {
        val e__1_: salvo.aws.AwsError = ((e as salvo.Union2.U2<*, *>).value as salvo.aws.AwsError)
        return "${e__1_.code}: ${e__1_.message}"
    }
    val e__2_: salvo.aws.sqs.SqsError = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.SqsError)
    if ((e__2_.code == "QueueDoesNotExist")) {
        return "no such queue"
    }
    val e__3_: salvo.aws.sqs.SqsError = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.SqsError)
    return "the service refused: ${e__3_.code}"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun roundTrip(sqs_: salvo.aws.sqs.Sqs, console_: salvo.std.core.console.Console, name: String) {
    val created: salvo.Union2<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.aws.sqs.__Codec_CreateQueueOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_)))) })
        sqs_.createQueue(salvo.aws.sqs.CreateQueueInput(queueName = name, attributes = null, tags = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>
    }
    if ((created is salvo.Union2.U2<*, *>)) {
        val created__1_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>> = ((created as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>)
        salvo.std.core.console.println__Str_(console_, "create_queue: ${salvo.main.describe(salvo.std.core.checked.detach(created__1_))}")
        null
        return
    }
    val created__2_: salvo.aws.sqs.CreateQueueOutput = ((created as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.CreateQueueOutput)
    val url: String = when {
        (created__2_.queueUrl != null) -> {
            val __narrowed__3_: String = created__2_.queueUrl!!
            __narrowed__3_
        }
        else -> {
            "?"
        }
    }
    salvo.std.core.console.println__Str_(console_, "created ${url}")
    val sent: salvo.Union2<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_)))) })
        sqs_.sendMessage(salvo.aws.sqs.SendMessageInput(queueUrl = url, messageBody = "hello from Salvo", delaySeconds = null, messageAttributes = null, messageSystemAttributes = null, messageDeduplicationId = null, messageGroupId = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>
    }
    when {
        (sent is salvo.Union2.U1<*, *>) -> {
            val sent__4_: salvo.aws.sqs.SendMessageOutput = ((sent as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.SendMessageOutput)
            salvo.std.core.console.println__Str_(console_, "sent ${when {
                (sent__4_.messageId != null) -> {
                    val __narrowed__5_: String = sent__4_.messageId!!
                    __narrowed__5_
                }
                else -> {
                    "?"
                }
            }}")
        }
        (sent is salvo.Union2.U2<*, *>) -> {
            val sent__6_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>> = ((sent as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "send_message: ${salvo.main.describe(salvo.std.core.checked.detach(sent__6_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:47:5"))
        }
    }
    val got: salvo.Union2<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        sqs_.receiveMessage(salvo.aws.sqs.ReceiveMessageInput(queueUrl = url, attributeNames = null, messageSystemAttributeNames = null, messageAttributeNames = null, maxNumberOfMessages = 10, visibilityTimeout = null, waitTimeSeconds = null, receiveRequestAttemptId = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>
    }
    when {
        (got is salvo.Union2.U1<*, *>) -> {
            val got__7_: salvo.aws.sqs.ReceiveMessageOutput = ((got as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.ReceiveMessageOutput)
            val messages: List<salvo.aws.sqs.Message> = when {
                (got__7_.messages != null) -> {
                    val __narrowed__8_: List<salvo.aws.sqs.Message> = got__7_.messages!!
                    __narrowed__8_
                }
                else -> {
                    salvo.std.core.list.List()
                }
            }
            salvo.std.core.console.println__Str_(console_, "received ${salvo.std.core.list.sizePlatform_(messages)} message(s)")
            for (m in salvo.platform.std.core.list.each(messages)) {
                salvo.std.core.console.println__Str_(console_, "  ${when {
                    (m.body != null) -> {
                        val __narrowed__9_: String = m.body!!
                        __narrowed__9_
                    }
                    else -> {
                        ""
                    }
                }}")
            }
        }
        (got is salvo.Union2.U2<*, *>) -> {
            val got__10_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "receive_message: ${salvo.main.describe(salvo.std.core.checked.detach(got__10_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:59:5"))
        }
    }
    val gone: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_)))) })
        sqs_.deleteQueue(salvo.aws.sqs.DeleteQueueInput(queueUrl = url), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>
    }
    when {
        (gone is salvo.Union2.U1<*, *>) -> {
            val gone__11_: Unit = ((gone as salvo.Union2.U1<*, *>).value as Unit)
            salvo.std.core.console.println__Str_(console_, "deleted")
        }
        (gone is salvo.Union2.U2<*, *>) -> {
            val gone__12_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>> = ((gone as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "delete_queue: ${salvo.main.describe(salvo.std.core.checked.detach(gone__12_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:75:5"))
        }
    }
}

fun noQueue(url: String): salvo.aws.sqs.SqsError {
    return salvo.aws.sqs.SqsError(code = "QueueDoesNotExist", message = "no queue at ${url}", status = 400, requestId = null)
}

class MemSqs : salvo.aws.sqs.Sqs {
    var queues: salvo.platform.std.core.map.MutMap<String, List<String>> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, List<String>>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    override fun createQueue(input: salvo.aws.sqs.CreateQueueInput, reply: salvo.SalvoReply) {
        val url: String = "mem://${input.queueName}"
        if (!(salvo.std.core.map.containsKeyPlatform_(queues, url, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.std.core.map.putPlatform_(queues, url, salvo.std.core.list.List(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        }
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.sqs.CreateQueueOutput(queueUrl = url))), salvo.Union2Codec(salvo.aws.sqs.__Codec_CreateQueueOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun getQueueUrl(input: salvo.aws.sqs.GetQueueUrlInput, reply: salvo.SalvoReply) {
        val url: String = "mem://${input.queueName}"
        if (!(salvo.std.core.map.containsKeyPlatform_(queues, url, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.SalvoSched.replyWire(reply, salvo.Union2.U2<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.sqs.SqsError, salvo.aws.AwsError>(salvo.main.noQueue(url))))), salvo.Union2Codec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
            null
            return
        }
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.sqs.GetQueueUrlOutput(queueUrl = url))), salvo.Union2Codec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun sendMessage(input: salvo.aws.sqs.SendMessageInput, reply: salvo.SalvoReply) {
        val held: List<String>? = salvo.std.core.map.getPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((held == null)) {
            salvo.SalvoSched.replyWire(reply, salvo.Union2.U2<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.sqs.SqsError, salvo.aws.AwsError>(salvo.main.noQueue(input.queueUrl))))), salvo.Union2Codec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
            null
            return
        }
        val grown: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
        val held__1_: List<String> = held!!
        for (b in salvo.platform.std.core.list.each(held__1_)) {
            salvo.std.core.list.addPlatform_(grown, b)
        }
        val id: String = "m${(salvo.std.core.list.sizePlatform_(grown) + 1)}"
        salvo.std.core.list.addPlatform_(grown, input.messageBody)
        val stored: List<String> = grown
        salvo.std.core.map.putPlatform_(queues, input.queueUrl, stored, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.sqs.SendMessageOutput(md5OfMessageBody = null, md5OfMessageAttributes = null, md5OfMessageSystemAttributes = null, messageId = id, sequenceNumber = null))), salvo.Union2Codec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun receiveMessage(input: salvo.aws.sqs.ReceiveMessageInput, reply: salvo.SalvoReply) {
        val held: List<String>? = salvo.std.core.map.getPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((held == null)) {
            reply.send(salvo.Union2.U2<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.sqs.SqsError, salvo.aws.AwsError>(salvo.main.noQueue(input.queueUrl))))))
            null
            return
        }
        val out: salvo.platform.std.core.list.MutList<salvo.aws.sqs.Message> = mutableListOf<salvo.aws.sqs.Message>()
        var i: Int = 0
        val held__1_: List<String> = held!!
        for (b in salvo.platform.std.core.list.each(held__1_)) {
            i = (i + 1)
            salvo.std.core.list.addPlatform_(out, salvo.aws.sqs.Message(messageId = "m${i}", receiptHandle = "m${i}", md5OfBody = null, body = b, attributes = null, md5OfMessageAttributes = null, messageAttributes = null))
        }
        val messages: List<salvo.aws.sqs.Message> = out
        reply.send(salvo.Union2.U1<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(salvo.aws.sqs.ReceiveMessageOutput(messages = messages))))
    }
    override fun deleteMessage(input: salvo.aws.sqs.DeleteMessageInput, reply: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(Unit)), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
    override fun deleteQueue(input: salvo.aws.sqs.DeleteQueueInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.map.containsKeyPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.SalvoSched.replyWire(reply, salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.sqs.SqsError, salvo.aws.AwsError>(salvo.main.noQueue(input.queueUrl))))), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
            null
            return
        }
        salvo.std.core.map.removePlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.SalvoSched.replyWire(reply, salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>(salvo.std.core.result.ok(Unit)), salvo.Union2Codec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_))))
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    salvo.std.core.console.println__Str_(__handle__2_, "-- FakeSqs --")
    kotlin.run {
        val __use__3_: salvo.aws.sqs.FakeSqs = salvo.aws.sqs.FakeSqs()
        val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__4_: salvo.aws.sqs.Sqs = salvo.aws.sqs.__Mon_Sqs_(__use__3_, __lock___use__3__)
        val __handle__5_: salvo.aws.sqs.SqsCalls = salvo.aws.sqs.__Mon_SqsCalls_(__use__3_, __lock___use__3__)
        salvo.main.roundTrip(__handle__4_, __handle__2_, "orders")
        salvo.std.core.console.println__Str_(__handle__2_, "calls: ${salvo.std.core.list.toStr(__handle__5_.calls(), { __a0_ -> __a0_ })}")
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- MemSqs --")
    kotlin.run {
        val __use__6_: MemSqs = MemSqs()
        val __lock___use__6__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__7_: salvo.aws.sqs.Sqs = salvo.aws.sqs.__Mon_Sqs_(__use__6_, __lock___use__6__)
        salvo.main.roundTrip(__handle__7_, __handle__2_, "orders")
        val missing: salvo.Union2<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>> = kotlin.run {
            val (r, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.Union2Codec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(salvo.aws.sqs.__Codec_SqsError_, salvo.aws.__Codec_AwsError_)))) })
            __handle__7_.getQueueUrl(salvo.aws.sqs.GetQueueUrlInput(queueName = "nowhere", queueOwnerAwsAccountId = null), r)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>>
        }
        when {
            (missing is salvo.Union2.U1<*, *>) -> {
                val missing__8_: salvo.aws.sqs.GetQueueUrlOutput = ((missing as salvo.Union2.U1<*, *>).value as salvo.aws.sqs.GetQueueUrlOutput)
                salvo.std.core.console.println__Str_(__handle__2_, "unexpected: ${when {
                    (missing__8_.queueUrl != null) -> {
                        val __narrowed__9_: String = missing__8_.queueUrl!!
                        __narrowed__9_
                    }
                    else -> {
                        "?"
                    }
                }}")
            }
            (missing is salvo.Union2.U2<*, *>) -> {
                val missing__10_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>> = ((missing as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.sqs.SqsError, salvo.aws.AwsError>>)
                salvo.std.core.console.println__Str_(__handle__2_, "get_queue_url: ${salvo.main.describe(salvo.std.core.checked.detach(missing__10_))}")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:192:9"))
            }
        }
    }
}

