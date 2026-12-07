package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun show(v: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>): String {
    return when {
        (v is salvo.Union10.U1<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__1_: salvo.aws.ddb.AttributeValue.S = ((v as salvo.Union10.U1<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.S)
            return "\"${v__1_.value}\""
        }
        (v is salvo.Union10.U2<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__2_: salvo.aws.ddb.AttributeValue.N = ((v as salvo.Union10.U2<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.N)
            return v__2_.value
        }
        (v is salvo.Union10.U9<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__3_: salvo.aws.ddb.AttributeValue.Bool = ((v as salvo.Union10.U9<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Bool)
            return "${v__3_.value}"
        }
        (v is salvo.Union10.U10<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__4_: salvo.aws.ddb.AttributeValue.Null = ((v as salvo.Union10.U10<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Null)
            return "null"
        }
        (v is salvo.Union10.U4<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__5_: salvo.aws.ddb.AttributeValue.Ss = ((v as salvo.Union10.U4<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Ss)
            return "{${salvo.std.core.string.joinPlatform_(v__5_.value, ", ")}}"
        }
        (v is salvo.Union10.U5<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__6_: salvo.aws.ddb.AttributeValue.Ns = ((v as salvo.Union10.U5<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Ns)
            return "{${salvo.std.core.string.joinPlatform_(v__6_.value, ", ")}}"
        }
        (v is salvo.Union10.U3<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__7_: salvo.aws.ddb.AttributeValue.B = ((v as salvo.Union10.U3<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.B)
            return "<${salvo.std.core.bytes.sizePlatform_(v__7_.value)} bytes>"
        }
        (v is salvo.Union10.U6<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__8_: salvo.aws.ddb.AttributeValue.Bs = ((v as salvo.Union10.U6<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Bs)
            return "<${salvo.std.core.list.sizePlatform_(v__8_.value)} blobs>"
        }
        (v is salvo.Union10.U8<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__9_: salvo.aws.ddb.AttributeValue.L = ((v as salvo.Union10.U8<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.L)
            return "[${salvo.std.core.list.sizePlatform_(v__9_.value)} items]"
        }
        (v is salvo.Union10.U7<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__10_: salvo.aws.ddb.AttributeValue.M = ((v as salvo.Union10.U7<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.M)
            return "{${salvo.std.core.map.sizePlatform_(v__10_.value)} attrs}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:22:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun showItem(item: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>): String {
    val names: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    val __pass__1_: salvo.std.core.map.MapKeyIter<String> = salvo.std.core.map.keys(item)
    while (true) {
        val __step__2_: salvo.Union2<String, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapKeyIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: String = ((__step__2_ as salvo.Union2.U1<*, *>).value as String)
                val k: String = __emitted__3_
                salvo.std.core.list.addPlatform_(names, k)
            }
            else -> {
                break
            }
        }
    }
    val ks: List<String> = names
    val parts: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (k in salvo.platform.std.core.list.each(salvo.std.core.list.sort(ks, { __a0_, __a1_ -> salvo.__salvoCompare_(__a0_, __a1_) }))) {
        val v: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>? = salvo.std.core.map.getPlatform_(item, k, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((v == null)) {
            continue
        }
        val v__4_: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> = v!!
        salvo.std.core.list.addPlatform_(parts, "${k}=${salvo.main.show(v__4_)}")
    }
    val joined: List<String> = parts
    return "{${salvo.std.core.string.joinPlatform_(joined, ", ")}}"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun rebuild(item: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>): salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> {
    val out: salvo.platform.std.core.map.MutMap<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val __pass__1_: salvo.std.core.map.MapEntriesIter<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = salvo.std.core.map.iter(item)
    while (true) {
        val __step__2_: salvo.Union2<salvo.std.core.map.MapEntry<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = ((__step__2_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>)
                val __elem__4_: salvo.std.core.map.MapEntry<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = __emitted__3_
                val key: String = __elem__4_.key
                val value: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> = __elem__4_.value
                salvo.std.core.map.putPlatform_(out, key, value, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            }
            else -> {
                break
            }
        }
    }
    val result: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = out
    return result
}

fun s(value: String): salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> {
    return salvo.Union10.U1<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>(salvo.aws.ddb.AttributeValue.S(value = value))
}

fun n(value: String): salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> {
    return salvo.Union10.U2<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>(salvo.aws.ddb.AttributeValue.N(value = value))
}

fun boolean(value: Boolean): salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> {
    return salvo.Union10.U9<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>(salvo.aws.ddb.AttributeValue.Bool(value = value))
}

fun noTable(name: String): salvo.aws.ddb.DdbError {
    return salvo.aws.ddb.DdbError(code = "ResourceNotFoundException", message = "no table named ${name}", status = 400, requestId = null, item = null, throttlingReasons = null)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun roundTrip(ddb_: salvo.aws.ddb.Ddb, console_: salvo.std.core.console.Console, table: String) {
    val made: salvo.Union2<salvo.aws.ddb.CreateTableOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        ddb_.createTable(salvo.aws.ddb.CreateTableInput(attributeDefinitions = salvo.std.core.list.List__T_TArray_(salvo.aws.ddb.AttributeDefinition(attributeName = "id", attributeType = "S"), mutableListOf<salvo.aws.ddb.AttributeDefinition>()), tableName = table, keySchema = salvo.std.core.list.List__T_TArray_(salvo.aws.ddb.KeySchemaElement(attributeName = "id", keyType = "HASH"), mutableListOf<salvo.aws.ddb.KeySchemaElement>()), localSecondaryIndexes = null, globalSecondaryIndexes = null, billingMode = null, provisionedThroughput = null, streamSpecification = null, sseSpecification = null, tags = null, tableClass = null, deletionProtectionEnabled = null, warmThroughput = null, resourcePolicy = null, onDemandThroughput = null, globalTableSourceArn = null, globalTableSettingsReplicationMode = null, vectorIndexes = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.ddb.CreateTableOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>
    }
    when {
        (made is salvo.Union2.U1<*, *>) -> {
            val made__1_: salvo.aws.ddb.CreateTableOutput = ((made as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.CreateTableOutput)
            salvo.std.core.console.println__Str_(console_, "created table ${table}")
        }
        (made is salvo.Union2.U2<*, *>) -> {
            val made__2_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>> = ((made as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "create_table: ${salvo.main.describe(salvo.std.core.checked.detach(made__2_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:123:5"))
        }
    }
    val item: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = salvo.std.core.map.Map_platform_(mutableListOf<kotlin.Pair<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>(kotlin.Pair("id", salvo.main.s("user-42")), kotlin.Pair("name", salvo.main.s("Ada")), kotlin.Pair("age", salvo.main.n("37")), kotlin.Pair("active", salvo.main.boolean(true))), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    salvo.std.core.console.println__Str_(console_, "put ${salvo.main.showItem(item)}")
    val put: salvo.Union2<salvo.aws.ddb.PutItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        ddb_.putItem(salvo.aws.ddb.PutItemInput(tableName = table, item = item, expected = null, returnValues = null, returnConsumedCapacity = null, returnItemCollectionMetrics = null, conditionalOperator = null, conditionExpression = null, expressionAttributeNames = null, expressionAttributeValues = null, returnValuesOnConditionCheckFailure = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.ddb.PutItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>
    }
    when {
        (put is salvo.Union2.U1<*, *>) -> {
            val put__3_: salvo.aws.ddb.PutItemOutput = ((put as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.PutItemOutput)
        }
        (put is salvo.Union2.U2<*, *>) -> {
            val put__4_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>> = ((put as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "put_item: ${salvo.main.describe(salvo.std.core.checked.detach(put__4_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:144:5"))
        }
    }
    val got: salvo.Union2<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        ddb_.getItem(salvo.aws.ddb.GetItemInput(tableName = table, key = salvo.std.core.map.Map_platform_(mutableListOf<kotlin.Pair<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>(kotlin.Pair("id", salvo.main.s("user-42"))), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }), attributesToGet = null, consistentRead = null, returnConsumedCapacity = null, projectionExpression = null, expressionAttributeNames = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>
    }
    when {
        (got is salvo.Union2.U1<*, *>) -> {
            val got__5_: salvo.aws.ddb.GetItemOutput = ((got as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.GetItemOutput)
            val found: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>? = got__5_.item
            if ((found == null)) {
                salvo.std.core.console.println__Str_(console_, "got nothing")
            } else {
                val found__6_: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = found!!
                salvo.std.core.console.println__Str_(console_, "got ${salvo.main.showItem(found__6_)}")
            }
        }
        (got is salvo.Union2.U2<*, *>) -> {
            val got__7_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "get_item: ${salvo.main.describe(salvo.std.core.checked.detach(got__7_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:155:5"))
        }
    }
    val gone: salvo.Union2<salvo.aws.ddb.DeleteItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>> = kotlin.run {
        val (r, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
        ddb_.deleteItem(salvo.aws.ddb.DeleteItemInput(tableName = table, key = salvo.std.core.map.Map_platform_(mutableListOf<kotlin.Pair<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>(kotlin.Pair("id", salvo.main.s("user-42"))), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }), expected = null, conditionalOperator = null, returnValues = null, returnConsumedCapacity = null, returnItemCollectionMetrics = null, conditionExpression = null, expressionAttributeNames = null, expressionAttributeValues = null, returnValuesOnConditionCheckFailure = null), r)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.ddb.DeleteItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>
    }
    when {
        (gone is salvo.Union2.U1<*, *>) -> {
            val gone__8_: salvo.aws.ddb.DeleteItemOutput = ((gone as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.DeleteItemOutput)
            salvo.std.core.console.println__Str_(console_, "deleted user-42")
        }
        (gone is salvo.Union2.U2<*, *>) -> {
            val gone__9_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>> = ((gone as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>)
            salvo.std.core.console.println__Str_(console_, "delete_item: ${salvo.main.describe(salvo.std.core.checked.detach(gone__9_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:173:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun describe(e: salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>): String {
    if ((e is salvo.Union2.U2<*, *>)) {
        val e__1_: salvo.aws.AwsError = ((e as salvo.Union2.U2<*, *>).value as salvo.aws.AwsError)
        return "${e__1_.code}: ${e__1_.message}"
    }
    val e__2_: salvo.aws.ddb.DdbError = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.DdbError)
    if ((e__2_.code == "ResourceNotFoundException")) {
        return "no such table"
    }
    val e__3_: salvo.aws.ddb.DdbError = ((e as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.DdbError)
    return "the service refused: ${e__3_.code}"
}

class MemDdb : salvo.aws.ddb.Ddb {
    var rows: salvo.platform.std.core.map.MutMap<String, salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var tables: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    override fun createTable(input: salvo.aws.ddb.CreateTableInput, reply: salvo.SalvoReply) {
        salvo.std.core.set.addPlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        reply.send(salvo.Union2.U1<salvo.aws.ddb.CreateTableOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.CreateTableOutput(tableDescription = null))))
    }
    override fun deleteTable(input: salvo.aws.ddb.DeleteTableInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.set.containsPlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            reply.send(salvo.Union2.U2<salvo.aws.ddb.DeleteTableOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.ddb.DdbError, salvo.aws.AwsError>(salvo.main.noTable(input.tableName))))))
            null
            return
        }
        salvo.std.core.set.removePlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        reply.send(salvo.Union2.U1<salvo.aws.ddb.DeleteTableOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.DeleteTableOutput(tableDescription = null))))
    }
    override fun putItem(input: salvo.aws.ddb.PutItemInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.set.containsPlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            reply.send(salvo.Union2.U2<salvo.aws.ddb.PutItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.ddb.DdbError, salvo.aws.AwsError>(salvo.main.noTable(input.tableName))))))
            null
            return
        }
        val rowKey: String = "${input.tableName}\t${salvo.main.keyText(input.item, "id")}"
        salvo.std.core.map.putPlatform_(rows, rowKey, salvo.main.rebuild(input.item), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        reply.send(salvo.Union2.U1<salvo.aws.ddb.PutItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.PutItemOutput(attributes = null, consumedCapacity = null, itemCollectionMetrics = null))))
    }
    override fun getItem(input: salvo.aws.ddb.GetItemInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.set.containsPlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            reply.send(salvo.Union2.U2<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.ddb.DdbError, salvo.aws.AwsError>(salvo.main.noTable(input.tableName))))))
            null
            return
        }
        val rowKey: String = "${input.tableName}\t${salvo.main.keyText(input.key, "id")}"
        val row: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>? = salvo.std.core.map.getPlatform_(rows, rowKey, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((row == null)) {
            reply.send(salvo.Union2.U1<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.GetItemOutput(item = null, consumedCapacity = null))))
            null
            return
        }
        val row__1_: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>> = row!!
        reply.send(salvo.Union2.U1<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.GetItemOutput(item = salvo.main.rebuild(row__1_), consumedCapacity = null))))
    }
    override fun deleteItem(input: salvo.aws.ddb.DeleteItemInput, reply: salvo.SalvoReply) {
        if (!(salvo.std.core.set.containsPlatform_(tables, input.tableName, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }))) {
            reply.send(salvo.Union2.U2<salvo.aws.ddb.DeleteItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.aws.ddb.DdbError, salvo.aws.AwsError>(salvo.main.noTable(input.tableName))))))
            null
            return
        }
        val rowKey: String = "${input.tableName}\t${salvo.main.keyText(input.key, "id")}"
        if (salvo.std.core.map.containsKeyPlatform_(rows, rowKey, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            salvo.std.core.map.removePlatform_(rows, rowKey, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        }
        reply.send(salvo.Union2.U1<salvo.aws.ddb.DeleteItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.DeleteItemOutput(attributes = null, consumedCapacity = null, itemCollectionMetrics = null))))
    }
    override fun query(input: salvo.aws.ddb.QueryInput, reply: salvo.SalvoReply) {
        reply.send(salvo.Union2.U1<salvo.aws.ddb.QueryOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(salvo.aws.ddb.QueryOutput(items = null, count = 0, scannedCount = 0, lastEvaluatedKey = null, consumedCapacity = null))))
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun keyText(item: salvo.platform.std.core.map.Map<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>, name: String): String {
    val found: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>? = salvo.std.core.map.getPlatform_(item, name, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((found == null)) {
        return ""
    }
    val found__1_: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> = found!!
    val v: salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null> = found__1_
    return when {
        (v is salvo.Union10.U1<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__2_: salvo.aws.ddb.AttributeValue.S = ((v as salvo.Union10.U1<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.S)
            return v__2_.value
        }
        (v is salvo.Union10.U2<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__3_: salvo.aws.ddb.AttributeValue.N = ((v as salvo.Union10.U2<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.N)
            return v__3_.value
        }
        (v is salvo.Union10.U3<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__4_: salvo.aws.ddb.AttributeValue.B = ((v as salvo.Union10.U3<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.B)
            return ""
        }
        (v is salvo.Union10.U4<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__5_: salvo.aws.ddb.AttributeValue.Ss = ((v as salvo.Union10.U4<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Ss)
            return ""
        }
        (v is salvo.Union10.U5<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__6_: salvo.aws.ddb.AttributeValue.Ns = ((v as salvo.Union10.U5<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Ns)
            return ""
        }
        (v is salvo.Union10.U6<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__7_: salvo.aws.ddb.AttributeValue.Bs = ((v as salvo.Union10.U6<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Bs)
            return ""
        }
        (v is salvo.Union10.U7<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__8_: salvo.aws.ddb.AttributeValue.M = ((v as salvo.Union10.U7<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.M)
            return ""
        }
        (v is salvo.Union10.U8<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__9_: salvo.aws.ddb.AttributeValue.L = ((v as salvo.Union10.U8<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.L)
            return ""
        }
        (v is salvo.Union10.U9<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__10_: salvo.aws.ddb.AttributeValue.Bool = ((v as salvo.Union10.U9<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Bool)
            return ""
        }
        (v is salvo.Union10.U10<*, *, *, *, *, *, *, *, *, *>) -> {
            val v__11_: salvo.aws.ddb.AttributeValue.Null = ((v as salvo.Union10.U10<*, *, *, *, *, *, *, *, *, *>).value as salvo.aws.ddb.AttributeValue.Null)
            return ""
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:274:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_), kotlin.Pair("Timer", salvo.std.time.__PROTO_Timer_), kotlin.Pair("TimerCtl", salvo.std.time.__PROTO_TimerCtl_), kotlin.Pair("Wheel", salvo.std.runtime.timers.__PROTO_Wheel_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    salvo.std.core.console.println__Str_(__handle__2_, "-- FakeDdb --")
    kotlin.run {
        val __use__3_: salvo.aws.ddb.FakeDdb = salvo.aws.ddb.FakeDdb()
        val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__4_: salvo.aws.ddb.Ddb = salvo.aws.ddb.__Mon_Ddb_(__use__3_, __lock___use__3__)
        val __handle__5_: salvo.aws.ddb.DdbCalls = salvo.aws.ddb.__Mon_DdbCalls_(__use__3_, __lock___use__3__)
        salvo.main.roundTrip(__handle__4_, __handle__2_, "users")
        salvo.std.core.console.println__Str_(__handle__2_, "calls: ${salvo.std.core.list.toStr(__handle__5_.calls(), { __a0_ -> __a0_ })}")
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- MemDdb --")
    kotlin.run {
        val __use__6_: MemDdb = MemDdb()
        val __lock___use__6__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__7_: salvo.aws.ddb.Ddb = salvo.aws.ddb.__Mon_Ddb_(__use__6_, __lock___use__6__)
        salvo.main.roundTrip(__handle__7_, __handle__2_, "users")
        val missing: salvo.Union2<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>> = kotlin.run {
            val (r, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { _: ByteArray -> kotlin.Pair(false, null) })
            __handle__7_.getItem(salvo.aws.ddb.GetItemInput(tableName = "nowhere", key = salvo.std.core.map.Map_platform_(mutableListOf<kotlin.Pair<String, salvo.Union10<salvo.aws.ddb.AttributeValue.S, salvo.aws.ddb.AttributeValue.N, salvo.aws.ddb.AttributeValue.B, salvo.aws.ddb.AttributeValue.Ss, salvo.aws.ddb.AttributeValue.Ns, salvo.aws.ddb.AttributeValue.Bs, salvo.aws.ddb.AttributeValue.M, salvo.aws.ddb.AttributeValue.L, salvo.aws.ddb.AttributeValue.Bool, salvo.aws.ddb.AttributeValue.Null>>>(kotlin.Pair("id", salvo.main.s("x"))), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) }), attributesToGet = null, consistentRead = null, returnConsumedCapacity = null, projectionExpression = null, expressionAttributeNames = null), r)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.Union2<salvo.aws.ddb.GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>>
        }
        when {
            (missing is salvo.Union2.U1<*, *>) -> {
                val missing__8_: salvo.aws.ddb.GetItemOutput = ((missing as salvo.Union2.U1<*, *>).value as salvo.aws.ddb.GetItemOutput)
                salvo.std.core.console.println__Str_(__handle__2_, "unexpected ok")
            }
            (missing is salvo.Union2.U2<*, *>) -> {
                val missing__9_: salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>> = ((missing as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.aws.ddb.DdbError, salvo.aws.AwsError>>)
                salvo.std.core.console.println__Str_(__handle__2_, "get_item: ${salvo.main.describe(salvo.std.core.checked.detach(missing__9_))}")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:329:9"))
            }
        }
    }
}

