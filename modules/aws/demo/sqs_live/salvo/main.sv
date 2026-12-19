// Amazon SQS for real: creates a queue, sends a message, receives it, deletes
// it and the queue — through `aws/sqs/host`'s `HostSqs`, the platform's SDK.
//
// Not part of the test suite: it needs the SDKs and a service to talk to. It
// points at `http://localhost:4566` — `local_sqs.py` beside it, or LocalStack;
// see ../../README.md.

import aws/
import aws/sqs/
import aws/sqs/host/

fn say(what: Str, e: SqsFailure) [Console] -> None => what, e {
    when e {
        is AwsError e_awserror {
            println("${what} failed: no answer: ${e_awserror.code}: ${e_awserror.message}")
            return None
        }
        is SqsError e_sqserror {
            // The service's own error: a code from the model, or `Other`.
            if e_sqserror.code is "QueueDoesNotExist" {
                println("${what} failed: no such queue (HTTP ${e_sqserror.status})")
                return None
            }
            println("${what} failed: ${e_sqserror.code}: ${e_sqserror.message}")
        }
    }
}

fn main() [use] {
    use StdConsole()
    use HostSqs(AwsConfig {
        credentials: ProfileCredentials {},
        region: Region { code: "eu-west-1" },
        endpoint: "http://localhost:4566"
    })
    let created = waitfor r: Reply<Result<CreateQueueOutput, Checked<SqsFailure>>> {
        create_queue(CreateQueueInput { queue_name: "salvo-demo" }, r)
    }
    when created {
        is Err created_err {
            say("create_queue", detach(created_err))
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
                    say("send_message", detach(sent_err))
                }
            }
            let got = waitfor r: Reply<Result<ReceiveMessageOutput, Checked<SqsFailure>>> {
                receive_message(ReceiveMessageInput { queue_url: copy(url), wait_time_seconds: 1 }, r)
            }
            when got {
                is Ok got_ok {
                    for m in got_ok.messages ?: List<Message>() {
                        println("received: ${m.body ?: ""}")
                    }
                }
                is Err got_err {
                    say("receive_message", detach(got_err))
                }
            }
            let gone = waitfor r: Reply<Result<None, Checked<SqsFailure>>> {
                delete_queue(DeleteQueueInput { queue_url: copy(url) }, r)
            }
            when gone {
                is Ok {
                    println("deleted the queue")
                }
                is Err gone_err {
                    say("delete_queue", detach(gone_err))
                }
            }
            // A modeled error arrives as its own arm of `SqsError`.
            let missing = waitfor r: Reply<Result<GetQueueUrlOutput, Checked<SqsFailure>>> {
                get_queue_url(GetQueueUrlInput { queue_name: "salvo-demo" }, r)
            }
            when missing {
                is Ok missing_ok {
                    println("unexpected: ${missing_ok.queue_url ?: "?"}")
                }
                is Err missing_err {
                    say("get_queue_url", detach(missing_err))
                }
            }
        }
    }
}
