// Amazon DynamoDB from Salvo, with no AWS anywhere: the program is written
// against the generated `Ddb` effect, and two handlers that need no SDK stand
// in for the service.
//
// `aws/ddb` is generated from the service's Smithy model
// (`modules/aws/codegen`). Its central type, `AttributeValue`, is a Smithy
// union — a value is one of ten wire types — so the generator emits it as a
// **tagged union**: `type AttributeValue = S Str | N Str | … | M Map<Str,
// AttributeValue> | …`, one tag per wire type. An item is a
// `Map<Str, AttributeValue>`.
//
// Nothing here imports `aws/ddb/host`, so the build reaches no host glue and
// needs no SDK.

import aws/
import aws/ddb/

// Render one attribute value, in a line. Inside an arm, `v` is that arm's
// payload: a `Str` under `S`, a `List<Str>` under `Ss`.
fn show(v: AttributeValue) [] -> Str => v {
    when v {
        is S v_s {
            return "\"${v_s}\""
        }
        is N v_n {
            return copy(v_n)
        }
        is AttributeValue.Bool v_bool {
            return "${v_bool}"
        }
        is AttributeValue.Null {
            return "null"
        }
        is Ss v_ss {
            return "{${join(v_ss, ", ")}}"
        }
        is Ns v_ns {
            return "{${join(v_ns, ", ")}}"
        }
        is B v_b {
            return "<${size(v_b)} bytes>"
        }
        is Bs v_bs {
            return "<${size(v_bs)} blobs>"
        }
        is L v_l {
            return "[${size(v_l)} items]"
        }
        is M v_m {
            return "{${size(v_m)} attrs}"
        }
    }
}

// Render an item (a map of named attributes) in a stable order.
fn show_item(item: Map<Str, AttributeValue>) [] -> Str => item {
    let names = Mut List<Str>()
    for k in keys(item) {
        names.add(copy(k))
    }
    let ks: List<Str> = names
    let parts = Mut List<Str>()
    for k in sort(ks) {
        let v = get(item, k)
        if v is None {
            continue
        }
        let Some v_some = v
        parts.add("${k}=${show(copy(v_some))}")
    }
    let joined: List<Str> = parts
    return "{${join(joined, ", ")}}"
}

// A fresh owned copy of an item, built entry by entry. Copying each
// `AttributeValue` (a union of immutable arms) is supported on both backends,
// where copying the whole `Map` at once is not yet on Kotlin.
fn rebuild(item: Map<Str, AttributeValue>) [] -> Map<Str, AttributeValue> => item {
    let out: Mut Map<Str, AttributeValue> = Mut Map()
    for { key, value } in item {
        put(out, copy(key), copy(value))
    }
    let result: Map<Str, AttributeValue> = out
    return result
}

// A string attribute: the tag `S` over the string.
fn s(value: Str) [] -> AttributeValue => !value {
    return AttributeValue.S value
}

// A number attribute (DynamoDB numbers travel as decimal strings).
fn n(value: Str) [] -> AttributeValue => !value {
    return AttributeValue.N value
}

// A boolean attribute.
fn boolean(value: Bool) [] -> AttributeValue => value {
    return AttributeValue.Bool value
}

// The error the service answers for a table it does not have.
fn no_table(name: Str) [] -> DdbError => !name {
    return DdbError {
        code: "ResourceNotFoundException",
        message: "no table named ${name}",
        status: 400
    }
}

// A one-key item: the partition key `id` plus the given attributes, which the
// test workflow puts and gets back.
fn round_trip(table: Str) [Ddb, Console] => table {
    // Create the table so the double has somewhere to put the item.
    let made = waitfor r: Reply<Result<CreateTableOutput, Checked<DdbFailure>>> {
        create_table(CreateTableInput {
            table_name: copy(table),
            key_schema: List(KeySchemaElement { attribute_name: "id", key_type: "HASH" }),
            attribute_definitions: List(AttributeDefinition { attribute_name: "id", attribute_type: "S" })
        }, r)
    }
    when made {
        is Ok {
            println("created table ${table}")
        }
        is Err made_err {
            println("create_table: ${describe(detach(made_err))}")
        }
    }

    // Put an item: a map of named `AttributeValue`s.
    let item = Map(
        ("id", s("user-42")),
        ("name", s("Ada")),
        ("age", n("37")),
        ("active", boolean(true))
    )
    // Show the item (a kept read), then move it into the put.
    println("put ${show_item(item)}")
    let put = waitfor r: Reply<Result<PutItemOutput, Checked<DdbFailure>>> {
        put_item(PutItemInput { table_name: copy(table), item: item }, r)
    }
    when put {
        is Ok {}
        is Err put_err {
            println("put_item: ${describe(detach(put_err))}")
        }
    }

    // Get it back by key.
    let got = waitfor r: Reply<Result<GetItemOutput, Checked<DdbFailure>>> {
        get_item(GetItemInput { table_name: copy(table), key: Map(("id", s("user-42"))) }, r)
    }
    when got {
        is Ok got_ok {
            let found = got_ok.item
            if found is None {
                println("got nothing")
            } else {
                let Some found_some = found
                println("got ${show_item(found_some)}")
            }
        }
        is Err got_err {
            println("get_item: ${describe(detach(got_err))}")
        }
    }

    // Delete it.
    let gone = waitfor r: Reply<Result<DeleteItemOutput, Checked<DdbFailure>>> {
        delete_item(DeleteItemInput { table_name: copy(table), key: Map(("id", s("user-42"))) }, r)
    }
    when gone {
        is Ok {
            println("deleted user-42")
        }
        is Err gone_err {
            println("delete_item: ${describe(detach(gone_err))}")
        }
    }
}

// What a failure says, in a line.
fn describe(e: DdbFailure) [] -> Str => e {
    when e {
        is AwsError e_awserror {
            return "${e_awserror.code}: ${e_awserror.message}"
        }
        is DdbError e_ddberror {
            if e_ddberror.code is "ResourceNotFoundException" {
                return "no such table"
            }
            return "the service refused: ${e_ddberror.code}"
        }
    }
}

// DynamoDB in memory, written the way a test would: a flat map from a
// `table\tid` key to the whole item, with the set of known tables alongside.
// The generated effect is the contract, so any handler of it will do.
handler MemDdb for Ddb {
    state {
        rows: Mut Map<Str, Map<Str, AttributeValue>> = Mut Map()
        tables: Mut Set<Str> = Mut Set()
    }

    fn create_table(input: CreateTableInput, reply: Reply<Result<CreateTableOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        tables.add(copy(input.table_name))
        reply.send(Ok(CreateTableOutput {}))
    }

    fn delete_table(input: DeleteTableInput, reply: Reply<Result<DeleteTableOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        if !contains(tables, input.table_name) {
            reply.send(Err(checked<DdbFailure>(no_table(copy(input.table_name)) ::)))
            return None
        }
        remove(tables, input.table_name)
        reply.send(Ok(DeleteTableOutput {}))
    }

    fn put_item(input: PutItemInput, reply: Reply<Result<PutItemOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        if !contains(tables, input.table_name) {
            reply.send(Err(checked<DdbFailure>(no_table(copy(input.table_name)) ::)))
            return None
        }
        let row_key = "${input.table_name}\t${key_text(input.item, "id")}"
        put(rows, row_key, rebuild(input.item))
        reply.send(Ok(PutItemOutput {}))
    }

    fn get_item(input: GetItemInput, reply: Reply<Result<GetItemOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        if !contains(tables, input.table_name) {
            reply.send(Err(checked<DdbFailure>(no_table(copy(input.table_name)) ::)))
            return None
        }
        let row_key = "${input.table_name}\t${key_text(input.key, "id")}"
        let row = get(rows, row_key)
        if row is None {
            reply.send(Ok(GetItemOutput {}))
            return None
        }
        let Some row_some = row
        reply.send(Ok(GetItemOutput { item: rebuild(row_some) }))
    }

    fn delete_item(input: DeleteItemInput, reply: Reply<Result<DeleteItemOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        if !contains(tables, input.table_name) {
            reply.send(Err(checked<DdbFailure>(no_table(copy(input.table_name)) ::)))
            return None
        }
        let row_key = "${input.table_name}\t${key_text(input.key, "id")}"
        if contains_key(rows, row_key) {
            remove(rows, row_key)
        }
        reply.send(Ok(DeleteItemOutput {}))
    }

    fn query(input: QueryInput, reply: Reply<Result<QueryOutput, Checked<DdbFailure>>>) -> None
    => !input, !reply {
        // The double does not implement query expressions; a test that needs
        // them implements `Ddb` itself.
        reply.send(Ok(QueryOutput {}))
    }
}

// The string value of a key attribute, for the mem double's row id. Every key
// here is a string (`S`); a non-string key maps to the empty string.
fn key_text(item: Map<Str, AttributeValue>, name: Str) [] -> Str => item, !name {
    let found = get(item, name)
    if found is None {
        return ""
    }
    let Some found_some = found
    let v: AttributeValue = copy(found_some)
    when v {
        is S v_s2 {
            return copy(v_s2)
        }
        is N v_n2 {
            return copy(v_n2)
        }
        is B {
            return ""
        }
        is Ss {
            return ""
        }
        is Ns {
            return ""
        }
        is Bs {
            return ""
        }
        is M {
            return ""
        }
        is L {
            return ""
        }
        is AttributeValue.Bool {
            return ""
        }
        is AttributeValue.Null {
            return ""
        }
    }
}

fn main() [use] {
    use StdConsole()

    // 1. The generated recording fake: every call answered as an empty success
    //    where the output allows one, and noted by name.
    println("-- FakeDdb --")
    if true {
        use FakeDdb()
        round_trip("users")
        println("calls: ${calls()}")
    }

    // 2. A double with real item semantics.
    println("-- MemDdb --")
    if true {
        use MemDdb()
        round_trip("users")
        // A modeled error: a table that was never created.
        let missing = waitfor r: Reply<Result<GetItemOutput, Checked<DdbFailure>>> {
            get_item(GetItemInput { table_name: "nowhere", key: Map(("id", s("x"))) }, r)
        }
        when missing {
            is Ok {
                println("unexpected ok")
            }
            is Err missing_err {
                println("get_item: ${describe(detach(missing_err))}")
            }
        }
    }
}
