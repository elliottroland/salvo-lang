package salvo.aws.ddb

data class GetItemInput(
    val tableName: String,
    val key: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>,
    val attributesToGet: List<String>? = null,
    val consistentRead: Boolean? = null,
    val returnConsumedCapacity: String? = null,
    val projectionExpression: String? = null,
    val expressionAttributeNames: salvo.platform.std.core.map.Map<String, String>? = null,
)

data class GetItemOutput(
    val item: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val consumedCapacity: ConsumedCapacity? = null,
)

data class ConsumedCapacity(
    val tableName: String? = null,
    val capacityUnits: Double? = null,
    val readCapacityUnits: Double? = null,
    val writeCapacityUnits: Double? = null,
    val table: Capacity? = null,
    val localSecondaryIndexes: salvo.platform.std.core.map.Map<String, Capacity>? = null,
    val globalSecondaryIndexes: salvo.platform.std.core.map.Map<String, Capacity>? = null,
    val vectorIndexes: salvo.platform.std.core.map.Map<String, VectorCapacity>? = null,
)

data class Capacity(
    val readCapacityUnits: Double? = null,
    val writeCapacityUnits: Double? = null,
    val capacityUnits: Double? = null,
)

object __Codec_Capacity_ : salvo.WireCodec<Capacity> {
    override fun enc(v: Capacity, out: salvo.WireOut) {
        salvo.OptCodec(salvo.DoubleCodec).enc(v.readCapacityUnits, out)
        salvo.OptCodec(salvo.DoubleCodec).enc(v.writeCapacityUnits, out)
        salvo.OptCodec(salvo.DoubleCodec).enc(v.capacityUnits, out)
    }
    override fun dec(inp: salvo.WireIn): Capacity = Capacity(salvo.OptCodec(salvo.DoubleCodec).dec(inp), salvo.OptCodec(salvo.DoubleCodec).dec(inp), salvo.OptCodec(salvo.DoubleCodec).dec(inp))
}

data class VectorCapacity(
    val vectorSearchRequestBytes: Double? = null,
    val vectorWriteRequestBytes: Double? = null,
)

object __Codec_VectorCapacity_ : salvo.WireCodec<VectorCapacity> {
    override fun enc(v: VectorCapacity, out: salvo.WireOut) {
        salvo.OptCodec(salvo.DoubleCodec).enc(v.vectorSearchRequestBytes, out)
        salvo.OptCodec(salvo.DoubleCodec).enc(v.vectorWriteRequestBytes, out)
    }
    override fun dec(inp: salvo.WireIn): VectorCapacity = VectorCapacity(salvo.OptCodec(salvo.DoubleCodec).dec(inp), salvo.OptCodec(salvo.DoubleCodec).dec(inp))
}

data class ThrottlingReason(
    val reason: String? = null,
    val resource: String? = null,
)

object __Codec_ThrottlingReason_ : salvo.WireCodec<ThrottlingReason> {
    override fun enc(v: ThrottlingReason, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.reason, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.resource, out)
    }
    override fun dec(inp: salvo.WireIn): ThrottlingReason = ThrottlingReason(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class PutItemInput(
    val tableName: String,
    val item: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>,
    val expected: salvo.platform.std.core.map.Map<String, ExpectedAttributeValue>? = null,
    val returnValues: String? = null,
    val returnConsumedCapacity: String? = null,
    val returnItemCollectionMetrics: String? = null,
    val conditionalOperator: String? = null,
    val conditionExpression: String? = null,
    val expressionAttributeNames: salvo.platform.std.core.map.Map<String, String>? = null,
    val expressionAttributeValues: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val returnValuesOnConditionCheckFailure: String? = null,
)

data class ExpectedAttributeValue(
    val value: salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>? = null,
    val exists: Boolean? = null,
    val comparisonOperator: String? = null,
    val attributeValueList: List<salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
)

data class PutItemOutput(
    val attributes: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val consumedCapacity: ConsumedCapacity? = null,
    val itemCollectionMetrics: ItemCollectionMetrics? = null,
)

data class ItemCollectionMetrics(
    val itemCollectionKey: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val sizeEstimateRangeGb: List<Double>? = null,
)

data class DeleteItemInput(
    val tableName: String,
    val key: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>,
    val expected: salvo.platform.std.core.map.Map<String, ExpectedAttributeValue>? = null,
    val conditionalOperator: String? = null,
    val returnValues: String? = null,
    val returnConsumedCapacity: String? = null,
    val returnItemCollectionMetrics: String? = null,
    val conditionExpression: String? = null,
    val expressionAttributeNames: salvo.platform.std.core.map.Map<String, String>? = null,
    val expressionAttributeValues: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val returnValuesOnConditionCheckFailure: String? = null,
)

data class DeleteItemOutput(
    val attributes: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val consumedCapacity: ConsumedCapacity? = null,
    val itemCollectionMetrics: ItemCollectionMetrics? = null,
)

data class QueryInput(
    val tableName: String,
    val indexName: String? = null,
    val select: String? = null,
    val attributesToGet: List<String>? = null,
    val limit: Int? = null,
    val consistentRead: Boolean? = null,
    val keyConditions: salvo.platform.std.core.map.Map<String, Condition>? = null,
    val queryFilter: salvo.platform.std.core.map.Map<String, Condition>? = null,
    val conditionalOperator: String? = null,
    val scanIndexForward: Boolean? = null,
    val exclusiveStartKey: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val returnConsumedCapacity: String? = null,
    val projectionExpression: String? = null,
    val filterExpression: String? = null,
    val keyConditionExpression: String? = null,
    val expressionAttributeNames: salvo.platform.std.core.map.Map<String, String>? = null,
    val expressionAttributeValues: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
)

data class Condition(
    val attributeValueList: List<salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val comparisonOperator: String,
)

data class QueryOutput(
    val items: List<salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>>? = null,
    val count: Int = 0,
    val scannedCount: Int = 0,
    val lastEvaluatedKey: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val consumedCapacity: ConsumedCapacity? = null,
)

data class CreateTableInput(
    val attributeDefinitions: List<AttributeDefinition>? = null,
    val tableName: String,
    val keySchema: List<KeySchemaElement>? = null,
    val localSecondaryIndexes: List<LocalSecondaryIndex>? = null,
    val globalSecondaryIndexes: List<GlobalSecondaryIndex>? = null,
    val billingMode: String? = null,
    val provisionedThroughput: ProvisionedThroughput? = null,
    val streamSpecification: StreamSpecification? = null,
    val sseSpecification: SSESpecification? = null,
    val tags: List<Tag>? = null,
    val tableClass: String? = null,
    val deletionProtectionEnabled: Boolean? = null,
    val warmThroughput: WarmThroughput? = null,
    val resourcePolicy: String? = null,
    val onDemandThroughput: OnDemandThroughput? = null,
    val globalTableSourceArn: String? = null,
    val globalTableSettingsReplicationMode: String? = null,
    val vectorIndexes: List<VectorIndex>? = null,
)

object __Codec_CreateTableInput_ : salvo.WireCodec<CreateTableInput> {
    override fun enc(v: CreateTableInput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.ListCodec(__Codec_AttributeDefinition_)).enc(v.attributeDefinitions, out)
        salvo.StrCodec.enc(v.tableName, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).enc(v.keySchema, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_LocalSecondaryIndex_)).enc(v.localSecondaryIndexes, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_GlobalSecondaryIndex_)).enc(v.globalSecondaryIndexes, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.billingMode, out)
        salvo.OptCodec(__Codec_ProvisionedThroughput_).enc(v.provisionedThroughput, out)
        salvo.OptCodec(__Codec_StreamSpecification_).enc(v.streamSpecification, out)
        salvo.OptCodec(__Codec_SSESpecification_).enc(v.sseSpecification, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_Tag_)).enc(v.tags, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.tableClass, out)
        salvo.OptCodec(salvo.BoolCodec).enc(v.deletionProtectionEnabled, out)
        salvo.OptCodec(__Codec_WarmThroughput_).enc(v.warmThroughput, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.resourcePolicy, out)
        salvo.OptCodec(__Codec_OnDemandThroughput_).enc(v.onDemandThroughput, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.globalTableSourceArn, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.globalTableSettingsReplicationMode, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_VectorIndex_)).enc(v.vectorIndexes, out)
    }
    override fun dec(inp: salvo.WireIn): CreateTableInput = CreateTableInput(salvo.OptCodec(salvo.ListCodec(__Codec_AttributeDefinition_)).dec(inp), salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_LocalSecondaryIndex_)).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_GlobalSecondaryIndex_)).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughput_).dec(inp), salvo.OptCodec(__Codec_StreamSpecification_).dec(inp), salvo.OptCodec(__Codec_SSESpecification_).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_Tag_)).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(__Codec_WarmThroughput_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughput_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_VectorIndex_)).dec(inp))
}

data class AttributeDefinition(
    val attributeName: String,
    val attributeType: String,
)

object __Codec_AttributeDefinition_ : salvo.WireCodec<AttributeDefinition> {
    override fun enc(v: AttributeDefinition, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.attributeName, out)
        salvo.StrCodec.enc(v.attributeType, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeDefinition = AttributeDefinition(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class KeySchemaElement(
    val attributeName: String,
    val keyType: String,
)

object __Codec_KeySchemaElement_ : salvo.WireCodec<KeySchemaElement> {
    override fun enc(v: KeySchemaElement, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.attributeName, out)
        salvo.StrCodec.enc(v.keyType, out)
    }
    override fun dec(inp: salvo.WireIn): KeySchemaElement = KeySchemaElement(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class LocalSecondaryIndex(
    val indexName: String,
    val keySchema: List<KeySchemaElement>,
    val projection: Projection,
)

object __Codec_LocalSecondaryIndex_ : salvo.WireCodec<LocalSecondaryIndex> {
    override fun enc(v: LocalSecondaryIndex, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.indexName, out)
        salvo.ListCodec(__Codec_KeySchemaElement_).enc(v.keySchema, out)
        __Codec_Projection_.enc(v.projection, out)
    }
    override fun dec(inp: salvo.WireIn): LocalSecondaryIndex = LocalSecondaryIndex(salvo.StrCodec.dec(inp), salvo.ListCodec(__Codec_KeySchemaElement_).dec(inp), __Codec_Projection_.dec(inp))
}

data class Projection(
    val projectionType: String? = null,
    val nonKeyAttributes: List<String>? = null,
)

object __Codec_Projection_ : salvo.WireCodec<Projection> {
    override fun enc(v: Projection, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.projectionType, out)
        salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).enc(v.nonKeyAttributes, out)
    }
    override fun dec(inp: salvo.WireIn): Projection = Projection(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(salvo.StrCodec)).dec(inp))
}

data class GlobalSecondaryIndex(
    val indexName: String,
    val keySchema: List<KeySchemaElement>,
    val projection: Projection,
    val provisionedThroughput: ProvisionedThroughput? = null,
    val onDemandThroughput: OnDemandThroughput? = null,
    val warmThroughput: WarmThroughput? = null,
)

object __Codec_GlobalSecondaryIndex_ : salvo.WireCodec<GlobalSecondaryIndex> {
    override fun enc(v: GlobalSecondaryIndex, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.indexName, out)
        salvo.ListCodec(__Codec_KeySchemaElement_).enc(v.keySchema, out)
        __Codec_Projection_.enc(v.projection, out)
        salvo.OptCodec(__Codec_ProvisionedThroughput_).enc(v.provisionedThroughput, out)
        salvo.OptCodec(__Codec_OnDemandThroughput_).enc(v.onDemandThroughput, out)
        salvo.OptCodec(__Codec_WarmThroughput_).enc(v.warmThroughput, out)
    }
    override fun dec(inp: salvo.WireIn): GlobalSecondaryIndex = GlobalSecondaryIndex(salvo.StrCodec.dec(inp), salvo.ListCodec(__Codec_KeySchemaElement_).dec(inp), __Codec_Projection_.dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughput_).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughput_).dec(inp), salvo.OptCodec(__Codec_WarmThroughput_).dec(inp))
}

data class ProvisionedThroughput(
    val readCapacityUnits: Long,
    val writeCapacityUnits: Long,
)

object __Codec_ProvisionedThroughput_ : salvo.WireCodec<ProvisionedThroughput> {
    override fun enc(v: ProvisionedThroughput, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.readCapacityUnits, out)
        salvo.LongCodec.enc(v.writeCapacityUnits, out)
    }
    override fun dec(inp: salvo.WireIn): ProvisionedThroughput = ProvisionedThroughput(salvo.LongCodec.dec(inp), salvo.LongCodec.dec(inp))
}

data class OnDemandThroughput(
    val maxReadRequestUnits: Long? = null,
    val maxWriteRequestUnits: Long? = null,
)

object __Codec_OnDemandThroughput_ : salvo.WireCodec<OnDemandThroughput> {
    override fun enc(v: OnDemandThroughput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.maxReadRequestUnits, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.maxWriteRequestUnits, out)
    }
    override fun dec(inp: salvo.WireIn): OnDemandThroughput = OnDemandThroughput(salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp))
}

data class WarmThroughput(
    val readUnitsPerSecond: Long? = null,
    val writeUnitsPerSecond: Long? = null,
)

object __Codec_WarmThroughput_ : salvo.WireCodec<WarmThroughput> {
    override fun enc(v: WarmThroughput, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.readUnitsPerSecond, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.writeUnitsPerSecond, out)
    }
    override fun dec(inp: salvo.WireIn): WarmThroughput = WarmThroughput(salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp))
}

data class StreamSpecification(
    val streamEnabled: Boolean,
    val streamViewType: String? = null,
)

object __Codec_StreamSpecification_ : salvo.WireCodec<StreamSpecification> {
    override fun enc(v: StreamSpecification, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.streamEnabled, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.streamViewType, out)
    }
    override fun dec(inp: salvo.WireIn): StreamSpecification = StreamSpecification(salvo.BoolCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class SSESpecification(
    val enabled: Boolean? = null,
    val sseType: String? = null,
    val kmsMasterKeyId: String? = null,
)

object __Codec_SSESpecification_ : salvo.WireCodec<SSESpecification> {
    override fun enc(v: SSESpecification, out: salvo.WireOut) {
        salvo.OptCodec(salvo.BoolCodec).enc(v.enabled, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseType, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.kmsMasterKeyId, out)
    }
    override fun dec(inp: salvo.WireIn): SSESpecification = SSESpecification(salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class Tag(
    val key: String,
    val value: String,
)

object __Codec_Tag_ : salvo.WireCodec<Tag> {
    override fun enc(v: Tag, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.key, out)
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): Tag = Tag(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class VectorIndex(
    val indexName: String,
    val vectorAttribute: VectorAttributeDefinition,
    val searchSchema: List<SearchSchemaElement>? = null,
    val projection: Projection,
    val dimensions: Long,
    val distanceFunction: String,
)

object __Codec_VectorIndex_ : salvo.WireCodec<VectorIndex> {
    override fun enc(v: VectorIndex, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.indexName, out)
        __Codec_VectorAttributeDefinition_.enc(v.vectorAttribute, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_SearchSchemaElement_)).enc(v.searchSchema, out)
        __Codec_Projection_.enc(v.projection, out)
        salvo.LongCodec.enc(v.dimensions, out)
        salvo.StrCodec.enc(v.distanceFunction, out)
    }
    override fun dec(inp: salvo.WireIn): VectorIndex = VectorIndex(salvo.StrCodec.dec(inp), __Codec_VectorAttributeDefinition_.dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_SearchSchemaElement_)).dec(inp), __Codec_Projection_.dec(inp), salvo.LongCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class VectorAttributeDefinition(
    val attributeName: String,
)

object __Codec_VectorAttributeDefinition_ : salvo.WireCodec<VectorAttributeDefinition> {
    override fun enc(v: VectorAttributeDefinition, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.attributeName, out)
    }
    override fun dec(inp: salvo.WireIn): VectorAttributeDefinition = VectorAttributeDefinition(salvo.StrCodec.dec(inp))
}

data class SearchSchemaElement(
    val attributeName: String,
    val searchSchemaElementType: String,
)

object __Codec_SearchSchemaElement_ : salvo.WireCodec<SearchSchemaElement> {
    override fun enc(v: SearchSchemaElement, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.attributeName, out)
        salvo.StrCodec.enc(v.searchSchemaElementType, out)
    }
    override fun dec(inp: salvo.WireIn): SearchSchemaElement = SearchSchemaElement(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class CreateTableOutput(
    val tableDescription: TableDescription? = null,
)

object __Codec_CreateTableOutput_ : salvo.WireCodec<CreateTableOutput> {
    override fun enc(v: CreateTableOutput, out: salvo.WireOut) {
        salvo.OptCodec(__Codec_TableDescription_).enc(v.tableDescription, out)
    }
    override fun dec(inp: salvo.WireIn): CreateTableOutput = CreateTableOutput(salvo.OptCodec(__Codec_TableDescription_).dec(inp))
}

data class TableDescription(
    val attributeDefinitions: List<AttributeDefinition>? = null,
    val tableName: String? = null,
    val keySchema: List<KeySchemaElement>? = null,
    val tableStatus: String? = null,
    val creationDateTime: salvo.std.time.Instant? = null,
    val provisionedThroughput: ProvisionedThroughputDescription? = null,
    val tableSizeBytes: Long? = null,
    val itemCount: Long? = null,
    val tableArn: String? = null,
    val tableId: String? = null,
    val billingModeSummary: BillingModeSummary? = null,
    val localSecondaryIndexes: List<LocalSecondaryIndexDescription>? = null,
    val globalSecondaryIndexes: List<GlobalSecondaryIndexDescription>? = null,
    val streamSpecification: StreamSpecification? = null,
    val latestStreamLabel: String? = null,
    val latestStreamArn: String? = null,
    val globalTableVersion: String? = null,
    val replicas: List<ReplicaDescription>? = null,
    val globalTableWitnesses: List<GlobalTableWitnessDescription>? = null,
    val globalTableSettingsReplicationMode: String? = null,
    val restoreSummary: RestoreSummary? = null,
    val sseDescription: SSEDescription? = null,
    val archivalSummary: ArchivalSummary? = null,
    val tableClassSummary: TableClassSummary? = null,
    val deletionProtectionEnabled: Boolean? = null,
    val onDemandThroughput: OnDemandThroughput? = null,
    val warmThroughput: TableWarmThroughputDescription? = null,
    val multiRegionConsistency: String? = null,
    val vectorIndexes: List<VectorIndexDescription>? = null,
)

object __Codec_TableDescription_ : salvo.WireCodec<TableDescription> {
    override fun enc(v: TableDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.ListCodec(__Codec_AttributeDefinition_)).enc(v.attributeDefinitions, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.tableName, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).enc(v.keySchema, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.tableStatus, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.creationDateTime, out)
        salvo.OptCodec(__Codec_ProvisionedThroughputDescription_).enc(v.provisionedThroughput, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.tableSizeBytes, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.itemCount, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.tableArn, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.tableId, out)
        salvo.OptCodec(__Codec_BillingModeSummary_).enc(v.billingModeSummary, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_LocalSecondaryIndexDescription_)).enc(v.localSecondaryIndexes, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_GlobalSecondaryIndexDescription_)).enc(v.globalSecondaryIndexes, out)
        salvo.OptCodec(__Codec_StreamSpecification_).enc(v.streamSpecification, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.latestStreamLabel, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.latestStreamArn, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.globalTableVersion, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_ReplicaDescription_)).enc(v.replicas, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_GlobalTableWitnessDescription_)).enc(v.globalTableWitnesses, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.globalTableSettingsReplicationMode, out)
        salvo.OptCodec(__Codec_RestoreSummary_).enc(v.restoreSummary, out)
        salvo.OptCodec(__Codec_SSEDescription_).enc(v.sseDescription, out)
        salvo.OptCodec(__Codec_ArchivalSummary_).enc(v.archivalSummary, out)
        salvo.OptCodec(__Codec_TableClassSummary_).enc(v.tableClassSummary, out)
        salvo.OptCodec(salvo.BoolCodec).enc(v.deletionProtectionEnabled, out)
        salvo.OptCodec(__Codec_OnDemandThroughput_).enc(v.onDemandThroughput, out)
        salvo.OptCodec(__Codec_TableWarmThroughputDescription_).enc(v.warmThroughput, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.multiRegionConsistency, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_VectorIndexDescription_)).enc(v.vectorIndexes, out)
    }
    override fun dec(inp: salvo.WireIn): TableDescription = TableDescription(salvo.OptCodec(salvo.ListCodec(__Codec_AttributeDefinition_)).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughputDescription_).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_BillingModeSummary_).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_LocalSecondaryIndexDescription_)).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_GlobalSecondaryIndexDescription_)).dec(inp), salvo.OptCodec(__Codec_StreamSpecification_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_ReplicaDescription_)).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_GlobalTableWitnessDescription_)).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_RestoreSummary_).dec(inp), salvo.OptCodec(__Codec_SSEDescription_).dec(inp), salvo.OptCodec(__Codec_ArchivalSummary_).dec(inp), salvo.OptCodec(__Codec_TableClassSummary_).dec(inp), salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughput_).dec(inp), salvo.OptCodec(__Codec_TableWarmThroughputDescription_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_VectorIndexDescription_)).dec(inp))
}

data class ProvisionedThroughputDescription(
    val lastIncreaseDateTime: salvo.std.time.Instant? = null,
    val lastDecreaseDateTime: salvo.std.time.Instant? = null,
    val numberOfDecreasesToday: Long? = null,
    val readCapacityUnits: Long? = null,
    val writeCapacityUnits: Long? = null,
)

object __Codec_ProvisionedThroughputDescription_ : salvo.WireCodec<ProvisionedThroughputDescription> {
    override fun enc(v: ProvisionedThroughputDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.lastIncreaseDateTime, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.lastDecreaseDateTime, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.numberOfDecreasesToday, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.readCapacityUnits, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.writeCapacityUnits, out)
    }
    override fun dec(inp: salvo.WireIn): ProvisionedThroughputDescription = ProvisionedThroughputDescription(salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp))
}

data class BillingModeSummary(
    val billingMode: String? = null,
    val lastUpdateToPayPerRequestDateTime: salvo.std.time.Instant? = null,
)

object __Codec_BillingModeSummary_ : salvo.WireCodec<BillingModeSummary> {
    override fun enc(v: BillingModeSummary, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.billingMode, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.lastUpdateToPayPerRequestDateTime, out)
    }
    override fun dec(inp: salvo.WireIn): BillingModeSummary = BillingModeSummary(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp))
}

data class LocalSecondaryIndexDescription(
    val indexName: String? = null,
    val keySchema: List<KeySchemaElement>? = null,
    val projection: Projection? = null,
    val indexSizeBytes: Long? = null,
    val itemCount: Long? = null,
    val indexArn: String? = null,
)

object __Codec_LocalSecondaryIndexDescription_ : salvo.WireCodec<LocalSecondaryIndexDescription> {
    override fun enc(v: LocalSecondaryIndexDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.indexName, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).enc(v.keySchema, out)
        salvo.OptCodec(__Codec_Projection_).enc(v.projection, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.indexSizeBytes, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.itemCount, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.indexArn, out)
    }
    override fun dec(inp: salvo.WireIn): LocalSecondaryIndexDescription = LocalSecondaryIndexDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).dec(inp), salvo.OptCodec(__Codec_Projection_).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class GlobalSecondaryIndexDescription(
    val indexName: String? = null,
    val keySchema: List<KeySchemaElement>? = null,
    val projection: Projection? = null,
    val indexStatus: String? = null,
    val backfilling: Boolean? = null,
    val provisionedThroughput: ProvisionedThroughputDescription? = null,
    val indexSizeBytes: Long? = null,
    val itemCount: Long? = null,
    val indexArn: String? = null,
    val onDemandThroughput: OnDemandThroughput? = null,
    val warmThroughput: GlobalSecondaryIndexWarmThroughputDescription? = null,
)

object __Codec_GlobalSecondaryIndexDescription_ : salvo.WireCodec<GlobalSecondaryIndexDescription> {
    override fun enc(v: GlobalSecondaryIndexDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.indexName, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).enc(v.keySchema, out)
        salvo.OptCodec(__Codec_Projection_).enc(v.projection, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.indexStatus, out)
        salvo.OptCodec(salvo.BoolCodec).enc(v.backfilling, out)
        salvo.OptCodec(__Codec_ProvisionedThroughputDescription_).enc(v.provisionedThroughput, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.indexSizeBytes, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.itemCount, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.indexArn, out)
        salvo.OptCodec(__Codec_OnDemandThroughput_).enc(v.onDemandThroughput, out)
        salvo.OptCodec(__Codec_GlobalSecondaryIndexWarmThroughputDescription_).enc(v.warmThroughput, out)
    }
    override fun dec(inp: salvo.WireIn): GlobalSecondaryIndexDescription = GlobalSecondaryIndexDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_KeySchemaElement_)).dec(inp), salvo.OptCodec(__Codec_Projection_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughputDescription_).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughput_).dec(inp), salvo.OptCodec(__Codec_GlobalSecondaryIndexWarmThroughputDescription_).dec(inp))
}

data class GlobalSecondaryIndexWarmThroughputDescription(
    val readUnitsPerSecond: Long? = null,
    val writeUnitsPerSecond: Long? = null,
    val status: String? = null,
)

object __Codec_GlobalSecondaryIndexWarmThroughputDescription_ : salvo.WireCodec<GlobalSecondaryIndexWarmThroughputDescription> {
    override fun enc(v: GlobalSecondaryIndexWarmThroughputDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.readUnitsPerSecond, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.writeUnitsPerSecond, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.status, out)
    }
    override fun dec(inp: salvo.WireIn): GlobalSecondaryIndexWarmThroughputDescription = GlobalSecondaryIndexWarmThroughputDescription(salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ReplicaDescription(
    val regionName: String? = null,
    val replicaStatus: String? = null,
    val replicaArn: String? = null,
    val replicaStatusDescription: String? = null,
    val replicaStatusPercentProgress: String? = null,
    val kmsMasterKeyId: String? = null,
    val provisionedThroughputOverride: ProvisionedThroughputOverride? = null,
    val onDemandThroughputOverride: OnDemandThroughputOverride? = null,
    val warmThroughput: TableWarmThroughputDescription? = null,
    val globalSecondaryIndexes: List<ReplicaGlobalSecondaryIndexDescription>? = null,
    val replicaInaccessibleDateTime: salvo.std.time.Instant? = null,
    val replicaTableClassSummary: TableClassSummary? = null,
    val globalTableSettingsReplicationMode: String? = null,
)

object __Codec_ReplicaDescription_ : salvo.WireCodec<ReplicaDescription> {
    override fun enc(v: ReplicaDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.regionName, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.replicaStatus, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.replicaArn, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.replicaStatusDescription, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.replicaStatusPercentProgress, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.kmsMasterKeyId, out)
        salvo.OptCodec(__Codec_ProvisionedThroughputOverride_).enc(v.provisionedThroughputOverride, out)
        salvo.OptCodec(__Codec_OnDemandThroughputOverride_).enc(v.onDemandThroughputOverride, out)
        salvo.OptCodec(__Codec_TableWarmThroughputDescription_).enc(v.warmThroughput, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_ReplicaGlobalSecondaryIndexDescription_)).enc(v.globalSecondaryIndexes, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.replicaInaccessibleDateTime, out)
        salvo.OptCodec(__Codec_TableClassSummary_).enc(v.replicaTableClassSummary, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.globalTableSettingsReplicationMode, out)
    }
    override fun dec(inp: salvo.WireIn): ReplicaDescription = ReplicaDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughputOverride_).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughputOverride_).dec(inp), salvo.OptCodec(__Codec_TableWarmThroughputDescription_).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_ReplicaGlobalSecondaryIndexDescription_)).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(__Codec_TableClassSummary_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ProvisionedThroughputOverride(
    val readCapacityUnits: Long? = null,
)

object __Codec_ProvisionedThroughputOverride_ : salvo.WireCodec<ProvisionedThroughputOverride> {
    override fun enc(v: ProvisionedThroughputOverride, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.readCapacityUnits, out)
    }
    override fun dec(inp: salvo.WireIn): ProvisionedThroughputOverride = ProvisionedThroughputOverride(salvo.OptCodec(salvo.LongCodec).dec(inp))
}

data class OnDemandThroughputOverride(
    val maxReadRequestUnits: Long? = null,
)

object __Codec_OnDemandThroughputOverride_ : salvo.WireCodec<OnDemandThroughputOverride> {
    override fun enc(v: OnDemandThroughputOverride, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.maxReadRequestUnits, out)
    }
    override fun dec(inp: salvo.WireIn): OnDemandThroughputOverride = OnDemandThroughputOverride(salvo.OptCodec(salvo.LongCodec).dec(inp))
}

data class TableWarmThroughputDescription(
    val readUnitsPerSecond: Long? = null,
    val writeUnitsPerSecond: Long? = null,
    val status: String? = null,
)

object __Codec_TableWarmThroughputDescription_ : salvo.WireCodec<TableWarmThroughputDescription> {
    override fun enc(v: TableWarmThroughputDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.LongCodec).enc(v.readUnitsPerSecond, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.writeUnitsPerSecond, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.status, out)
    }
    override fun dec(inp: salvo.WireIn): TableWarmThroughputDescription = TableWarmThroughputDescription(salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ReplicaGlobalSecondaryIndexDescription(
    val indexName: String? = null,
    val provisionedThroughputOverride: ProvisionedThroughputOverride? = null,
    val onDemandThroughputOverride: OnDemandThroughputOverride? = null,
    val warmThroughput: GlobalSecondaryIndexWarmThroughputDescription? = null,
)

object __Codec_ReplicaGlobalSecondaryIndexDescription_ : salvo.WireCodec<ReplicaGlobalSecondaryIndexDescription> {
    override fun enc(v: ReplicaGlobalSecondaryIndexDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.indexName, out)
        salvo.OptCodec(__Codec_ProvisionedThroughputOverride_).enc(v.provisionedThroughputOverride, out)
        salvo.OptCodec(__Codec_OnDemandThroughputOverride_).enc(v.onDemandThroughputOverride, out)
        salvo.OptCodec(__Codec_GlobalSecondaryIndexWarmThroughputDescription_).enc(v.warmThroughput, out)
    }
    override fun dec(inp: salvo.WireIn): ReplicaGlobalSecondaryIndexDescription = ReplicaGlobalSecondaryIndexDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(__Codec_ProvisionedThroughputOverride_).dec(inp), salvo.OptCodec(__Codec_OnDemandThroughputOverride_).dec(inp), salvo.OptCodec(__Codec_GlobalSecondaryIndexWarmThroughputDescription_).dec(inp))
}

data class TableClassSummary(
    val tableClass: String? = null,
    val lastUpdateDateTime: salvo.std.time.Instant? = null,
)

object __Codec_TableClassSummary_ : salvo.WireCodec<TableClassSummary> {
    override fun enc(v: TableClassSummary, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.tableClass, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.lastUpdateDateTime, out)
    }
    override fun dec(inp: salvo.WireIn): TableClassSummary = TableClassSummary(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp))
}

data class GlobalTableWitnessDescription(
    val regionName: String? = null,
    val witnessStatus: String? = null,
)

object __Codec_GlobalTableWitnessDescription_ : salvo.WireCodec<GlobalTableWitnessDescription> {
    override fun enc(v: GlobalTableWitnessDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.regionName, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.witnessStatus, out)
    }
    override fun dec(inp: salvo.WireIn): GlobalTableWitnessDescription = GlobalTableWitnessDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class RestoreSummary(
    val sourceBackupArn: String? = null,
    val sourceTableArn: String? = null,
    val restoreDateTime: salvo.std.time.Instant,
    val restoreInProgress: Boolean,
)

object __Codec_RestoreSummary_ : salvo.WireCodec<RestoreSummary> {
    override fun enc(v: RestoreSummary, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.sourceBackupArn, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sourceTableArn, out)
        salvo.std.time.__Codec_Instant_.enc(v.restoreDateTime, out)
        salvo.BoolCodec.enc(v.restoreInProgress, out)
    }
    override fun dec(inp: salvo.WireIn): RestoreSummary = RestoreSummary(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.std.time.__Codec_Instant_.dec(inp), salvo.BoolCodec.dec(inp))
}

data class SSEDescription(
    val status: String? = null,
    val sseType: String? = null,
    val kmsMasterKeyArn: String? = null,
    val inaccessibleEncryptionDateTime: salvo.std.time.Instant? = null,
)

object __Codec_SSEDescription_ : salvo.WireCodec<SSEDescription> {
    override fun enc(v: SSEDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.status, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.sseType, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.kmsMasterKeyArn, out)
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.inaccessibleEncryptionDateTime, out)
    }
    override fun dec(inp: salvo.WireIn): SSEDescription = SSEDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp))
}

data class ArchivalSummary(
    val archivalDateTime: salvo.std.time.Instant? = null,
    val archivalReason: String? = null,
    val archivalBackupArn: String? = null,
)

object __Codec_ArchivalSummary_ : salvo.WireCodec<ArchivalSummary> {
    override fun enc(v: ArchivalSummary, out: salvo.WireOut) {
        salvo.OptCodec(salvo.std.time.__Codec_Instant_).enc(v.archivalDateTime, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.archivalReason, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.archivalBackupArn, out)
    }
    override fun dec(inp: salvo.WireIn): ArchivalSummary = ArchivalSummary(salvo.OptCodec(salvo.std.time.__Codec_Instant_).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class VectorIndexDescription(
    val indexName: String? = null,
    val searchSchema: List<SearchSchemaElement>? = null,
    val projection: Projection? = null,
    val vectorAttribute: VectorAttributeDefinition? = null,
    val dimensions: Long? = null,
    val distanceFunction: String? = null,
    val indexStatus: String? = null,
    val backfilling: Boolean? = null,
    val indexSizeBytes: Long? = null,
    val itemCount: Long? = null,
    val indexArn: String? = null,
)

object __Codec_VectorIndexDescription_ : salvo.WireCodec<VectorIndexDescription> {
    override fun enc(v: VectorIndexDescription, out: salvo.WireOut) {
        salvo.OptCodec(salvo.StrCodec).enc(v.indexName, out)
        salvo.OptCodec(salvo.ListCodec(__Codec_SearchSchemaElement_)).enc(v.searchSchema, out)
        salvo.OptCodec(__Codec_Projection_).enc(v.projection, out)
        salvo.OptCodec(__Codec_VectorAttributeDefinition_).enc(v.vectorAttribute, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.dimensions, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.distanceFunction, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.indexStatus, out)
        salvo.OptCodec(salvo.BoolCodec).enc(v.backfilling, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.indexSizeBytes, out)
        salvo.OptCodec(salvo.LongCodec).enc(v.itemCount, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.indexArn, out)
    }
    override fun dec(inp: salvo.WireIn): VectorIndexDescription = VectorIndexDescription(salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.ListCodec(__Codec_SearchSchemaElement_)).dec(inp), salvo.OptCodec(__Codec_Projection_).dec(inp), salvo.OptCodec(__Codec_VectorAttributeDefinition_).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp), salvo.OptCodec(salvo.BoolCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.LongCodec).dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class DeleteTableInput(
    val tableName: String,
)

object __Codec_DeleteTableInput_ : salvo.WireCodec<DeleteTableInput> {
    override fun enc(v: DeleteTableInput, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.tableName, out)
    }
    override fun dec(inp: salvo.WireIn): DeleteTableInput = DeleteTableInput(salvo.StrCodec.dec(inp))
}

data class DeleteTableOutput(
    val tableDescription: TableDescription? = null,
)

object __Codec_DeleteTableOutput_ : salvo.WireCodec<DeleteTableOutput> {
    override fun enc(v: DeleteTableOutput, out: salvo.WireOut) {
        salvo.OptCodec(__Codec_TableDescription_).enc(v.tableDescription, out)
    }
    override fun dec(inp: salvo.WireIn): DeleteTableOutput = DeleteTableOutput(salvo.OptCodec(__Codec_TableDescription_).dec(inp))
}

object AttributeValue {
    data class S(
        val value: String,
    )
    data class N(
        val value: String,
    )
    data class B(
        val value: salvo.platform.std.core.bytes.Bytes,
    )
    data class Ss(
        val value: List<String>,
    )
    data class Ns(
        val value: List<String>,
    )
    data class Bs(
        val value: List<salvo.platform.std.core.bytes.Bytes>,
    )
    data class M(
        val value: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>,
    )
    data class L(
        val value: List<salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>,
    )
    data class Bool(
        val value: Boolean,
    )
    data class Null(
        val value: Boolean,
    )
}

object __Codec_AttributeValue_S_ : salvo.WireCodec<AttributeValue.S> {
    override fun enc(v: AttributeValue.S, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.S = AttributeValue.S(salvo.StrCodec.dec(inp))
}

object __Codec_AttributeValue_N_ : salvo.WireCodec<AttributeValue.N> {
    override fun enc(v: AttributeValue.N, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.N = AttributeValue.N(salvo.StrCodec.dec(inp))
}

object __Codec_AttributeValue_B_ : salvo.WireCodec<AttributeValue.B> {
    override fun enc(v: AttributeValue.B, out: salvo.WireOut) {
        salvo.BytesCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.B = AttributeValue.B(salvo.BytesCodec.dec(inp))
}

object __Codec_AttributeValue_Ss_ : salvo.WireCodec<AttributeValue.Ss> {
    override fun enc(v: AttributeValue.Ss, out: salvo.WireOut) {
        salvo.ListCodec(salvo.StrCodec).enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.Ss = AttributeValue.Ss(salvo.ListCodec(salvo.StrCodec).dec(inp))
}

object __Codec_AttributeValue_Ns_ : salvo.WireCodec<AttributeValue.Ns> {
    override fun enc(v: AttributeValue.Ns, out: salvo.WireOut) {
        salvo.ListCodec(salvo.StrCodec).enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.Ns = AttributeValue.Ns(salvo.ListCodec(salvo.StrCodec).dec(inp))
}

object __Codec_AttributeValue_Bs_ : salvo.WireCodec<AttributeValue.Bs> {
    override fun enc(v: AttributeValue.Bs, out: salvo.WireOut) {
        salvo.ListCodec(salvo.BytesCodec).enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.Bs = AttributeValue.Bs(salvo.ListCodec(salvo.BytesCodec).dec(inp))
}

object __Codec_AttributeValue_Bool_ : salvo.WireCodec<AttributeValue.Bool> {
    override fun enc(v: AttributeValue.Bool, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.Bool = AttributeValue.Bool(salvo.BoolCodec.dec(inp))
}

object __Codec_AttributeValue_Null_ : salvo.WireCodec<AttributeValue.Null> {
    override fun enc(v: AttributeValue.Null, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): AttributeValue.Null = AttributeValue.Null(salvo.BoolCodec.dec(inp))
}

// Factories for the host: one per arm of the union [platform-factory].
object AttributeValues {
    fun s(value: AttributeValue.S): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U1(value)
    fun n(value: AttributeValue.N): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U2(value)
    fun b(value: AttributeValue.B): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U3(value)
    fun ss(value: AttributeValue.Ss): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U4(value)
    fun ns(value: AttributeValue.Ns): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U5(value)
    fun bs(value: AttributeValue.Bs): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U6(value)
    fun m(value: AttributeValue.M): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U7(value)
    fun l(value: AttributeValue.L): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U8(value)
    fun bool(value: AttributeValue.Bool): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U9(value)
    fun `null`(value: AttributeValue.Null): salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null> = salvo.Union10.U10(value)
}

data class DdbError(
    val code: String,
    val message: String,
    val status: Int,
    val requestId: String? = null,
    val item: salvo.platform.std.core.map.Map<String, salvo.Union10<AttributeValue.S, AttributeValue.N, AttributeValue.B, AttributeValue.Ss, AttributeValue.Ns, AttributeValue.Bs, AttributeValue.M, AttributeValue.L, AttributeValue.Bool, AttributeValue.Null>>? = null,
    val throttlingReasons: List<ThrottlingReason>? = null,
)


// Factories for the host: one per arm of the union [platform-factory].
object DdbFailures {
    fun ddbError(value: DdbError): salvo.Union2<DdbError, salvo.aws.AwsError> = salvo.Union2.U1(value)
    fun awsError(value: salvo.aws.AwsError): salvo.Union2<DdbError, salvo.aws.AwsError> = salvo.Union2.U2(value)
}

interface Ddb {
    fun getItem(input: GetItemInput, reply: salvo.SalvoReply)
    fun putItem(input: PutItemInput, reply: salvo.SalvoReply)
    fun deleteItem(input: DeleteItemInput, reply: salvo.SalvoReply)
    fun query(input: QueryInput, reply: salvo.SalvoReply)
    fun createTable(input: CreateTableInput, reply: salvo.SalvoReply)
    fun deleteTable(input: DeleteTableInput, reply: salvo.SalvoReply)
}

class __Mon_Ddb_(
    private val inner: Ddb,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Ddb {
    override fun getItem(input: GetItemInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.getItem(input, reply) } finally { lock.unlock() }
    }
    override fun putItem(input: PutItemInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.putItem(input, reply) } finally { lock.unlock() }
    }
    override fun deleteItem(input: DeleteItemInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.deleteItem(input, reply) } finally { lock.unlock() }
    }
    override fun query(input: QueryInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.query(input, reply) } finally { lock.unlock() }
    }
    override fun createTable(input: CreateTableInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.createTable(input, reply) } finally { lock.unlock() }
    }
    override fun deleteTable(input: DeleteTableInput, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.deleteTable(input, reply) } finally { lock.unlock() }
    }
}

interface DdbCalls {
    fun calls(): List<String>
}

class __Mon_DdbCalls_(
    private val inner: DdbCalls,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : DdbCalls {
    override fun calls(): List<String> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.calls() } finally { lock.unlock() }
    }
}

class FakeDdb : Ddb, DdbCalls {
    var recorded: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    override fun getItem(input: GetItemInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "get_item")
        reply.send(salvo.Union2.U1<GetItemOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(GetItemOutput(item = null, consumedCapacity = null))))
    }
    override fun putItem(input: PutItemInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "put_item")
        reply.send(salvo.Union2.U1<PutItemOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(PutItemOutput(attributes = null, consumedCapacity = null, itemCollectionMetrics = null))))
    }
    override fun deleteItem(input: DeleteItemInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "delete_item")
        reply.send(salvo.Union2.U1<DeleteItemOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(DeleteItemOutput(attributes = null, consumedCapacity = null, itemCollectionMetrics = null))))
    }
    override fun query(input: QueryInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "query")
        reply.send(salvo.Union2.U2<QueryOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U2<DdbError, salvo.aws.AwsError>(salvo.aws.AwsError(code = "NotStubbed", message = "FakeDdb cannot answer query"))))))
    }
    override fun createTable(input: CreateTableInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "create_table")
        reply.send(salvo.Union2.U1<CreateTableOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(CreateTableOutput(tableDescription = null))))
    }
    override fun deleteTable(input: DeleteTableInput, reply: salvo.SalvoReply) {
        salvo.std.core.list.addPlatform_(recorded, "delete_table")
        reply.send(salvo.Union2.U1<DeleteTableOutput, salvo.std.core.checked.Checked<salvo.Union2<DdbError, salvo.aws.AwsError>>>(salvo.std.core.result.Ok(DeleteTableOutput(tableDescription = null))))
    }
    override fun calls(): List<String> {
        return recorded.toMutableList()
    }
}

