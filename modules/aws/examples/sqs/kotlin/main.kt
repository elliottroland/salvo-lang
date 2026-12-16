package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(e: salvo.aws.sqs.SqsFailure): String {
    return when {
        (e is salvo.aws.sqs.SqsFailure.AwsError) -> {
            val eAwserror: salvo.aws.AwsError = ((e as salvo.aws.sqs.SqsFailure.AwsError).value as salvo.aws.AwsError)
            return "${eAwserror.code}: ${eAwserror.message}"
        }
        (e is salvo.aws.sqs.SqsFailure.SqsError) -> {
            val eSqserror: salvo.aws.sqs.SqsError = ((e as salvo.aws.sqs.SqsFailure.SqsError).value as salvo.aws.sqs.SqsError)
            if ((eSqserror.code == "QueueDoesNotExist")) {
                return "no such queue"
            }
            return "the service refused: ${eSqserror.code}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:20:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun roundTrip(sqs_: salvo.aws.sqs.Sqs, console_: salvo.std.core.console.Console, name: String) {
    val created: salvo.std.core.result.Result<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_CreateQueueOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec()))) })
        sqs_.createQueue(salvo.aws.sqs.CreateQueueInput(queueName = name, attributes = null, tags = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>
    }
    when {
        (created is salvo.std.core.result.Result.Err<*, *>) -> {
            val createdErr: salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure> = ((created as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>)
            salvo.std.core.console.println__Str_(console_, "create_queue: ${salvo.main.describe(salvo.std.core.checked.detach(createdErr))}")
            null
            return
        }
        (created is salvo.std.core.result.Result.Ok<*, *>) -> {
            val createdOk: salvo.aws.sqs.CreateQueueOutput = ((created as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.sqs.CreateQueueOutput)
            val url: String = when {
                (createdOk.queueUrl != null) -> {
                    val __narrowed__1_: String = createdOk.queueUrl!!
                    __narrowed__1_
                }
                else -> {
                    "?"
                }
            }
            salvo.std.core.console.println__Str_(console_, "created ${url}")
            val sent: salvo.std.core.result.Result<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>> = kotlin.run {
                val (r, __wid_) = salvo.SalvoSched.waiter()
                salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec()))) })
                sqs_.sendMessage(salvo.aws.sqs.SendMessageInput(queueUrl = url, messageBody = "hello from Salvo", delaySeconds = null, messageAttributes = null, messageSystemAttributes = null, messageDeduplicationId = null, messageGroupId = null), r)
                salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>
            }
            when {
                (sent is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val sentOk: salvo.aws.sqs.SendMessageOutput = ((sent as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.sqs.SendMessageOutput)
                    salvo.std.core.console.println__Str_(console_, "sent ${when {
                        (sentOk.messageId != null) -> {
                            val __narrowed__2_: String = sentOk.messageId!!
                            __narrowed__2_
                        }
                        else -> {
                            "?"
                        }
                    }}")
                }
                (sent is salvo.std.core.result.Result.Err<*, *>) -> {
                    val sentErr: salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure> = ((sent as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>)
                    salvo.std.core.console.println__Str_(console_, "send_message: ${salvo.main.describe(salvo.std.core.checked.detach(sentErr))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:53:13"))
                }
            }
            val got: salvo.std.core.result.Result<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>> = kotlin.run {
                val (r, __wid_) = salvo.SalvoSched.waiter()
                salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
                sqs_.receiveMessage(salvo.aws.sqs.ReceiveMessageInput(queueUrl = url, attributeNames = null, messageSystemAttributeNames = null, messageAttributeNames = null, maxNumberOfMessages = 10, visibilityTimeout = null, waitTimeSeconds = null, receiveRequestAttemptId = null), r)
                salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>
            }
            when {
                (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val gotOk: salvo.aws.sqs.ReceiveMessageOutput = ((got as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.sqs.ReceiveMessageOutput)
                    val messages: List<salvo.aws.sqs.Message> = when {
                        (gotOk.messages != null) -> {
                            val __narrowed__3_: List<salvo.aws.sqs.Message> = gotOk.messages!!
                            __narrowed__3_
                        }
                        else -> {
                            salvo.std.core.list.List()
                        }
                    }
                    salvo.std.core.console.println__Str_(console_, "received ${salvo.std.core.list.sizePlatform_(messages)} message(s)")
                    for (m in salvo.platform.std.core.list.each(messages)) {
                        salvo.std.core.console.println__Str_(console_, "  ${when {
                            (m.body != null) -> {
                                val __narrowed__4_: String = m.body!!
                                __narrowed__4_
                            }
                            else -> {
                                ""
                            }
                        }}")
                    }
                }
                (got is salvo.std.core.result.Result.Err<*, *>) -> {
                    val gotErr: salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>)
                    salvo.std.core.console.println__Str_(console_, "receive_message: ${salvo.main.describe(salvo.std.core.checked.detach(gotErr))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:65:13"))
                }
            }
            val gone: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>> = kotlin.run {
                val (r, __wid_) = salvo.SalvoSched.waiter()
                salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec()))) })
                sqs_.deleteQueue(salvo.aws.sqs.DeleteQueueInput(queueUrl = url), r)
                salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>
            }
            when {
                (gone is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val gone__5_: Unit = ((gone as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                    salvo.std.core.console.println__Str_(console_, "deleted")
                }
                (gone is salvo.std.core.result.Result.Err<*, *>) -> {
                    val goneErr: salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure> = ((gone as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>)
                    salvo.std.core.console.println__Str_(console_, "delete_queue: ${salvo.main.describe(salvo.std.core.checked.detach(goneErr))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:81:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:41:5"))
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
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<salvo.aws.sqs.CreateQueueOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.aws.sqs.CreateQueueOutput(queueUrl = url)), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_CreateQueueOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
    }
    override fun getQueueUrl(input: salvo.aws.sqs.GetQueueUrlInput, reply: salvo.SalvoReply) {
        val url: String = "mem://${input.queueName}"
        if (!(salvo.std.core.map.containsKeyPlatform_(queues, url, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Err<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.std.core.checked.checked(salvo.aws.sqs.SqsFailure.SqsError(salvo.main.noQueue(url)))), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
            null
            return
        }
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.aws.sqs.GetQueueUrlOutput(queueUrl = url)), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
    }
    override fun sendMessage(input: salvo.aws.sqs.SendMessageInput, reply: salvo.SalvoReply) {
        val held: List<String>? = salvo.std.core.map.getPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((held == null)) {
            salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Err<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.std.core.checked.checked(salvo.aws.sqs.SqsFailure.SqsError(salvo.main.noQueue(input.queueUrl)))), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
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
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<salvo.aws.sqs.SendMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.aws.sqs.SendMessageOutput(md5OfMessageBody = null, md5OfMessageAttributes = null, md5OfMessageSystemAttributes = null, messageId = id, sequenceNumber = null)), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_SendMessageOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
    }
    override fun receiveMessage(input: salvo.aws.sqs.ReceiveMessageInput, reply: salvo.SalvoReply) {
        val held: List<String>? = salvo.std.core.map.getPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((held == null)) {
            reply.send(salvo.std.core.result.Result.Err<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.std.core.checked.checked(salvo.aws.sqs.SqsFailure.SqsError(salvo.main.noQueue(input.queueUrl)))))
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
        reply.send(salvo.std.core.result.Result.Ok<salvo.aws.sqs.ReceiveMessageOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.aws.sqs.ReceiveMessageOutput(messages = messages)))
    }
    override fun deleteMessage(input: salvo.aws.sqs.DeleteMessageInput, reply: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(Unit), salvo.unions.salvo_std_core_result_ResultCodec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
    }
    override fun deleteQueue(input: salvo.aws.sqs.DeleteQueueInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.map.containsKeyPlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(salvo.std.core.checked.checked(salvo.aws.sqs.SqsFailure.SqsError(salvo.main.noQueue(input.queueUrl)))), salvo.unions.salvo_std_core_result_ResultCodec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
            null
            return
        }
        salvo.std.core.map.removePlatform_(queues, input.queueUrl, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.SalvoSched.replyWire(reply, salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>(Unit), salvo.unions.salvo_std_core_result_ResultCodec(salvo.UnitCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec())))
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
        val missing: salvo.std.core.result.Result<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>> = kotlin.run {
            val (r, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.aws.sqs.__Codec_GetQueueUrlOutput_, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_aws_sqs_SqsFailureCodec()))) })
            __handle__7_.getQueueUrl(salvo.aws.sqs.GetQueueUrlInput(queueName = "nowhere", queueOwnerAwsAccountId = null), r)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.result.Result<salvo.aws.sqs.GetQueueUrlOutput, salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>>
        }
        when {
            (missing is salvo.std.core.result.Result.Ok<*, *>) -> {
                val missingOk: salvo.aws.sqs.GetQueueUrlOutput = ((missing as salvo.std.core.result.Result.Ok<*, *>).value as salvo.aws.sqs.GetQueueUrlOutput)
                salvo.std.core.console.println__Str_(__handle__2_, "unexpected: ${when {
                    (missingOk.queueUrl != null) -> {
                        val __narrowed__8_: String = missingOk.queueUrl!!
                        __narrowed__8_
                    }
                    else -> {
                        "?"
                    }
                }}")
            }
            (missing is salvo.std.core.result.Result.Err<*, *>) -> {
                val missingErr: salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure> = ((missing as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.aws.sqs.SqsFailure>)
                salvo.std.core.console.println__Str_(__handle__2_, "get_queue_url: ${salvo.main.describe(salvo.std.core.checked.detach(missingErr))}")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:200:9"))
            }
        }
    }
}

