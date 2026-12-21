// Amazon SQS from Salvo, with no AWS anywhere: the program is written against
// the generated `Sqs` effect, and two handlers that need no SDK stand in for
// the service.
//
// `aws/sqs` is generated from the service's Smithy model
// (`modules/aws/codegen`). Every operation takes a `Reply` and returns at once
// — the host implementation, `aws/sqs/host`'s `HostSqs`, answers from the
// SDK's own async machinery — so a caller either parks a continuation
// (`replyto`) or waits for the answer (`waitfor`), as it would for any actor.
//
// Nothing here imports `aws/sqs/host`, so the build reaches no host glue and
// needs neither SDK: a dependency's host libraries join a build only when its
// platform code is reached.

import aws/
import aws/sqs/

// What a failure says, in a line.
fn describe(e: SqsFailure) [] -> Str => e {
    when e {
        is AwsError e_awserror {
            return "${e_awserror.code}: ${e_awserror.message}"
        }
        is SqsError e_sqserror {
            // The service's own error: its code is a literal from the model, or
            // `Other` for one the model does not name.
            if e_sqserror.code is "QueueDoesNotExist" {
                return "no such queue"
            }
            return "the service refused: ${e_sqserror.code}"
        }
    }
}

// A small workflow against whatever `Sqs` is bound: make a queue, send to it,
// read it back, clean up. It declares `[Sqs]` and nothing else.
fn round_trip(name: Str) [Sqs, Console] => name {
    let created = waitfor r: Reply<Result<CreateQueueOutput, Checked<SqsFailure>>> {
        create_queue(CreateQueueInput { queue_name: copy(name) }, r)
    }
    when created {
        is Err created_err {
            println("create_queue: ${describe(detach(created_err))}")
            return None
        }
        is Ok created_ok {
            let url = created_ok.queue_url ?: "?"
            println("created ${url}")

            let sent = waitfor r: Reply<Result<SendMessageOutput, Checked<SqsFailure>>> {
                send_message(SendMessageInput { queue_url: copy(url), message_body: "hello from Salvo" }, r)
            }
            when sent {
                is Ok sent_ok {
                    println("sent ${sent_ok.message_id ?: "?"}")
                }
                is Err sent_err {
                    println("send_message: ${describe(detach(sent_err))}")
                }
            }

            let got = waitfor r: Reply<Result<ReceiveMessageOutput, Checked<SqsFailure>>> {
                receive_message(ReceiveMessageInput { queue_url: copy(url), max_number_of_messages: 10 }, r)
            }
            when got {
                is Ok got_ok {
                    let messages: List<Message> = got_ok.messages ?: List<Message>()
                    println("received ${size(messages)} message(s)")
                    for m in messages {
                        println("  ${m.body ?: ""}")
                    }
                }
                is Err got_err {
                    println("receive_message: ${describe(detach(got_err))}")
                }
            }

            let gone = waitfor r: Reply<Result<None, Checked<SqsFailure>>> {
                delete_queue(DeleteQueueInput { queue_url: copy(url) }, r)
            }
            when gone {
                is Ok {
                    println("deleted")
                }
                is Err gone_err {
                    println("delete_queue: ${describe(detach(gone_err))}")
                }
            }
        }
    }
}

// The error the service answers for a queue it does not have.
fn no_queue(url: Str) [] -> SqsError => !url {
    return SqsError { code: "QueueDoesNotExist", message: "no queue at ${url}", status: 400 }
}

// A queue service in memory, written the way a test would write one: the
// generated effect is the contract, so any handler of it will do. Queues are
// keyed by URL; a received message stays until deleted, as in SQS.
handler MemSqs for Sqs {
    state {
        queues: Mut Map<Str, List<Str>> = Mut Map()
    }

    fn create_queue(input: CreateQueueInput, reply: Reply<Result<CreateQueueOutput, Checked<SqsFailure>>>) -> None
    => !input, !reply {
        let url = "mem://${input.queue_name}"
        if !contains_key(queues, url) {
            put(queues, copy(url), List<Str>())
        }
        reply.send(Ok(CreateQueueOutput { queue_url: url }))
    }

    fn get_queue_url(input: GetQueueUrlInput, reply: Reply<Result<GetQueueUrlOutput, Checked<SqsFailure>>>) -> None
    => !input, !reply {
        let url = "mem://${input.queue_name}"
        if !contains_key(queues, url) {
            reply.send(Err(checked<SqsFailure>(no_queue(url) ::)))
            return None
        }
        reply.send(Ok(GetQueueUrlOutput { queue_url: url }))
    }

    fn send_message(input: SendMessageInput, reply: Reply<Result<SendMessageOutput, Checked<SqsFailure>>>) -> None
    => !input, !reply {
        let held = get(queues, input.queue_url)
        if held is None {
            reply.send(Err(checked<SqsFailure>(no_queue(copy(input.queue_url)) ::)))
            return None
        }
        let Some held_some = held
        let grown = Mut List<Str>()
        for b in held_some {
            grown.add(copy(b))
        }
        let id = "m${size(grown) + 1}"
        grown.add(copy(input.message_body))
        let stored: List<Str> = grown
        put(queues, copy(input.queue_url), stored)
        reply.send(Ok(SendMessageOutput { message_id: id }))
    }

    fn receive_message(
        input: ReceiveMessageInput,
        reply: Reply<Result<ReceiveMessageOutput, Checked<SqsFailure>>>
    ) -> None
    => !input, !reply {
        let held = get(queues, input.queue_url)
        if held is None {
            reply.send(Err(checked<SqsFailure>(no_queue(copy(input.queue_url)) ::)))
            return None
        }
        let Some held_some = held
        let out = Mut List<Message>()
        let i = 0
        for b in held_some {
            i = i + 1
            out.add(Message { message_id: "m${i}", receipt_handle: "m${i}", body: copy(b) })
        }
        let messages: List<Message> = out
        reply.send(Ok(ReceiveMessageOutput { messages: messages }))
    }

    fn delete_message(input: DeleteMessageInput, reply: Reply<Result<None, Checked<SqsFailure>>>) -> None
    => !input, !reply {
        reply.send(Ok(None))
    }

    fn delete_queue(input: DeleteQueueInput, reply: Reply<Result<None, Checked<SqsFailure>>>) -> None
    => !input, !reply {
        if !contains_key(queues, input.queue_url) {
            reply.send(Err(checked<SqsFailure>(no_queue(copy(input.queue_url)) ::)))
            return None
        }
        remove(queues, input.queue_url)
        reply.send(Ok(None))
    }
}

fn main() [use] {
    use StdConsole()

    // 1. The generated recording fake: every call answered as an empty success
    //    where the output allows one, and noted by name.
    println("-- FakeSqs --")
    if true {
        use FakeSqs()
        round_trip("orders")
        println("calls: ${calls()}")
    }

    // 2. A double with real queue semantics, for a test that needs answers.
    println("-- MemSqs --")
    if true {
        use MemSqs()
        round_trip("orders")
        // A modeled error arrives as `SqsError` with the model's code.
        let missing = waitfor r: Reply<Result<GetQueueUrlOutput, Checked<SqsFailure>>> {
            get_queue_url(GetQueueUrlInput { queue_name: "nowhere" }, r)
        }
        when missing {
            is Ok missing_ok {
                println("unexpected: ${missing_ok.queue_url ?: "?"}")
            }
            is Err missing_err {
                println("get_queue_url: ${describe(detach(missing_err))}")
            }
        }
    }
}
