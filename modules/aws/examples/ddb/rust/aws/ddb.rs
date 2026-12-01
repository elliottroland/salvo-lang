use crate::aws::AwsError;
use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_time::Instant;
use crate::std_core_map::Map;
use crate::std_core_list::add_platform_;
use crate::std_core_checked::checked;
use crate::std_core_result::err;
use crate::std_core_result::ok;


#[derive(Clone, Debug, PartialEq)]
pub struct GetItemInput {
    pub table_name: String,
    pub key: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
    pub attributes_to_get: Option<Vec<String>>,
    pub consistent_read: Option<bool>,
    pub return_consumed_capacity: Option<String>,
    pub projection_expression: Option<String>,
    pub expression_attribute_names: Option<crate::std_core_map::Map<String, String>>,
}
crate::lent::lent_by_clone!([] GetItemInput);

#[derive(Clone, Debug, PartialEq)]
pub struct GetItemOutput {
    pub item: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub consumed_capacity: Option<crate::aws_ddb::ConsumedCapacity>,
}
crate::lent::lent_by_clone!([] GetItemOutput);

#[derive(Clone, Debug, PartialEq)]
pub struct ConsumedCapacity {
    pub table_name: Option<String>,
    pub capacity_units: Option<f64>,
    pub read_capacity_units: Option<f64>,
    pub write_capacity_units: Option<f64>,
    pub table: Option<crate::aws_ddb::Capacity>,
    pub local_secondary_indexes: Option<crate::std_core_map::Map<String, crate::aws_ddb::Capacity>>,
    pub global_secondary_indexes: Option<crate::std_core_map::Map<String, crate::aws_ddb::Capacity>>,
    pub vector_indexes: Option<crate::std_core_map::Map<String, crate::aws_ddb::VectorCapacity>>,
}
crate::lent::lent_by_clone!([] ConsumedCapacity);

#[derive(Clone, Debug, PartialEq)]
pub struct Capacity {
    pub read_capacity_units: Option<f64>,
    pub write_capacity_units: Option<f64>,
    pub capacity_units: Option<f64>,
}
crate::lent::lent_by_clone!([] Capacity);

impl crate::wire::__Wire_ for Capacity {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_capacity_units, out);
        crate::wire::__Wire_::__enc_(&self.write_capacity_units, out);
        crate::wire::__Wire_::__enc_(&self.capacity_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_capacity_units: crate::wire::__Wire_::__dec_(r)?,
            write_capacity_units: crate::wire::__Wire_::__dec_(r)?,
            capacity_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VectorCapacity {
    pub vector_search_request_bytes: Option<f64>,
    pub vector_write_request_bytes: Option<f64>,
}
crate::lent::lent_by_clone!([] VectorCapacity);

impl crate::wire::__Wire_ for VectorCapacity {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.vector_search_request_bytes, out);
        crate::wire::__Wire_::__enc_(&self.vector_write_request_bytes, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            vector_search_request_bytes: crate::wire::__Wire_::__dec_(r)?,
            vector_write_request_bytes: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThrottlingReason {
    pub reason: Option<String>,
    pub resource: Option<String>,
}
crate::lent::lent_by_clone!([] ThrottlingReason);

impl crate::wire::__Wire_ for ThrottlingReason {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.reason, out);
        crate::wire::__Wire_::__enc_(&self.resource, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            reason: crate::wire::__Wire_::__dec_(r)?,
            resource: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PutItemInput {
    pub table_name: String,
    pub item: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
    pub expected: Option<crate::std_core_map::Map<String, crate::aws_ddb::ExpectedAttributeValue>>,
    pub return_values: Option<String>,
    pub return_consumed_capacity: Option<String>,
    pub return_item_collection_metrics: Option<String>,
    pub conditional_operator: Option<String>,
    pub condition_expression: Option<String>,
    pub expression_attribute_names: Option<crate::std_core_map::Map<String, String>>,
    pub expression_attribute_values: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub return_values_on_condition_check_failure: Option<String>,
}
crate::lent::lent_by_clone!([] PutItemInput);

#[derive(Clone, Debug, PartialEq)]
pub struct ExpectedAttributeValue {
    pub value: Option<crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
    pub exists: Option<bool>,
    pub comparison_operator: Option<String>,
    pub attribute_value_list: Option<Vec<crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
}
crate::lent::lent_by_clone!([] ExpectedAttributeValue);

#[derive(Clone, Debug, PartialEq)]
pub struct PutItemOutput {
    pub attributes: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub consumed_capacity: Option<crate::aws_ddb::ConsumedCapacity>,
    pub item_collection_metrics: Option<crate::aws_ddb::ItemCollectionMetrics>,
}
crate::lent::lent_by_clone!([] PutItemOutput);

#[derive(Clone, Debug, PartialEq)]
pub struct ItemCollectionMetrics {
    pub item_collection_key: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub size_estimate_range_gb: Option<Vec<f64>>,
}
crate::lent::lent_by_clone!([] ItemCollectionMetrics);

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteItemInput {
    pub table_name: String,
    pub key: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
    pub expected: Option<crate::std_core_map::Map<String, crate::aws_ddb::ExpectedAttributeValue>>,
    pub conditional_operator: Option<String>,
    pub return_values: Option<String>,
    pub return_consumed_capacity: Option<String>,
    pub return_item_collection_metrics: Option<String>,
    pub condition_expression: Option<String>,
    pub expression_attribute_names: Option<crate::std_core_map::Map<String, String>>,
    pub expression_attribute_values: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub return_values_on_condition_check_failure: Option<String>,
}
crate::lent::lent_by_clone!([] DeleteItemInput);

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteItemOutput {
    pub attributes: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub consumed_capacity: Option<crate::aws_ddb::ConsumedCapacity>,
    pub item_collection_metrics: Option<crate::aws_ddb::ItemCollectionMetrics>,
}
crate::lent::lent_by_clone!([] DeleteItemOutput);

#[derive(Clone, Debug, PartialEq)]
pub struct QueryInput {
    pub table_name: String,
    pub index_name: Option<String>,
    pub select: Option<String>,
    pub attributes_to_get: Option<Vec<String>>,
    pub limit: Option<i32>,
    pub consistent_read: Option<bool>,
    pub key_conditions: Option<crate::std_core_map::Map<String, crate::aws_ddb::Condition>>,
    pub query_filter: Option<crate::std_core_map::Map<String, crate::aws_ddb::Condition>>,
    pub conditional_operator: Option<String>,
    pub scan_index_forward: Option<bool>,
    pub exclusive_start_key: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub return_consumed_capacity: Option<String>,
    pub projection_expression: Option<String>,
    pub filter_expression: Option<String>,
    pub key_condition_expression: Option<String>,
    pub expression_attribute_names: Option<crate::std_core_map::Map<String, String>>,
    pub expression_attribute_values: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
}
crate::lent::lent_by_clone!([] QueryInput);

#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub attribute_value_list: Option<Vec<crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub comparison_operator: String,
}
crate::lent::lent_by_clone!([] Condition);

#[derive(Clone, Debug, PartialEq)]
pub struct QueryOutput {
    pub items: Option<Vec<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>>,
    pub count: i32,
    pub scanned_count: i32,
    pub last_evaluated_key: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub consumed_capacity: Option<crate::aws_ddb::ConsumedCapacity>,
}
crate::lent::lent_by_clone!([] QueryOutput);

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTableInput {
    pub attribute_definitions: Option<Vec<crate::aws_ddb::AttributeDefinition>>,
    pub table_name: String,
    pub key_schema: Option<Vec<crate::aws_ddb::KeySchemaElement>>,
    pub local_secondary_indexes: Option<Vec<crate::aws_ddb::LocalSecondaryIndex>>,
    pub global_secondary_indexes: Option<Vec<crate::aws_ddb::GlobalSecondaryIndex>>,
    pub billing_mode: Option<String>,
    pub provisioned_throughput: Option<crate::aws_ddb::ProvisionedThroughput>,
    pub stream_specification: Option<crate::aws_ddb::StreamSpecification>,
    pub sse_specification: Option<crate::aws_ddb::SSESpecification>,
    pub tags: Option<Vec<crate::aws_ddb::Tag>>,
    pub table_class: Option<String>,
    pub deletion_protection_enabled: Option<bool>,
    pub warm_throughput: Option<crate::aws_ddb::WarmThroughput>,
    pub resource_policy: Option<String>,
    pub on_demand_throughput: Option<crate::aws_ddb::OnDemandThroughput>,
    pub global_table_source_arn: Option<String>,
    pub global_table_settings_replication_mode: Option<String>,
    pub vector_indexes: Option<Vec<crate::aws_ddb::VectorIndex>>,
}
crate::lent::lent_by_clone!([] CreateTableInput);

impl crate::wire::__Wire_ for CreateTableInput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_definitions, out);
        crate::wire::__Wire_::__enc_(&self.table_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.local_secondary_indexes, out);
        crate::wire::__Wire_::__enc_(&self.global_secondary_indexes, out);
        crate::wire::__Wire_::__enc_(&self.billing_mode, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput, out);
        crate::wire::__Wire_::__enc_(&self.stream_specification, out);
        crate::wire::__Wire_::__enc_(&self.sse_specification, out);
        crate::wire::__Wire_::__enc_(&self.tags, out);
        crate::wire::__Wire_::__enc_(&self.table_class, out);
        crate::wire::__Wire_::__enc_(&self.deletion_protection_enabled, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
        crate::wire::__Wire_::__enc_(&self.resource_policy, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput, out);
        crate::wire::__Wire_::__enc_(&self.global_table_source_arn, out);
        crate::wire::__Wire_::__enc_(&self.global_table_settings_replication_mode, out);
        crate::wire::__Wire_::__enc_(&self.vector_indexes, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_definitions: crate::wire::__Wire_::__dec_(r)?,
            table_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            local_secondary_indexes: crate::wire::__Wire_::__dec_(r)?,
            global_secondary_indexes: crate::wire::__Wire_::__dec_(r)?,
            billing_mode: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput: crate::wire::__Wire_::__dec_(r)?,
            stream_specification: crate::wire::__Wire_::__dec_(r)?,
            sse_specification: crate::wire::__Wire_::__dec_(r)?,
            tags: crate::wire::__Wire_::__dec_(r)?,
            table_class: crate::wire::__Wire_::__dec_(r)?,
            deletion_protection_enabled: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
            resource_policy: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput: crate::wire::__Wire_::__dec_(r)?,
            global_table_source_arn: crate::wire::__Wire_::__dec_(r)?,
            global_table_settings_replication_mode: crate::wire::__Wire_::__dec_(r)?,
            vector_indexes: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeDefinition {
    pub attribute_name: String,
    pub attribute_type: String,
}
crate::lent::lent_by_clone!([] AttributeDefinition);

impl crate::wire::__Wire_ for AttributeDefinition {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_name, out);
        crate::wire::__Wire_::__enc_(&self.attribute_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_name: crate::wire::__Wire_::__dec_(r)?,
            attribute_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeySchemaElement {
    pub attribute_name: String,
    pub key_type: String,
}
crate::lent::lent_by_clone!([] KeySchemaElement);

impl crate::wire::__Wire_ for KeySchemaElement {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_name, out);
        crate::wire::__Wire_::__enc_(&self.key_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_name: crate::wire::__Wire_::__dec_(r)?,
            key_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocalSecondaryIndex {
    pub index_name: String,
    pub key_schema: Vec<crate::aws_ddb::KeySchemaElement>,
    pub projection: crate::aws_ddb::Projection,
}
crate::lent::lent_by_clone!([] LocalSecondaryIndex);

impl crate::wire::__Wire_ for LocalSecondaryIndex {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Projection {
    pub projection_type: Option<String>,
    pub non_key_attributes: Option<Vec<String>>,
}
crate::lent::lent_by_clone!([] Projection);

impl crate::wire::__Wire_ for Projection {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.projection_type, out);
        crate::wire::__Wire_::__enc_(&self.non_key_attributes, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            projection_type: crate::wire::__Wire_::__dec_(r)?,
            non_key_attributes: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSecondaryIndex {
    pub index_name: String,
    pub key_schema: Vec<crate::aws_ddb::KeySchemaElement>,
    pub projection: crate::aws_ddb::Projection,
    pub provisioned_throughput: Option<crate::aws_ddb::ProvisionedThroughput>,
    pub on_demand_throughput: Option<crate::aws_ddb::OnDemandThroughput>,
    pub warm_throughput: Option<crate::aws_ddb::WarmThroughput>,
}
crate::lent::lent_by_clone!([] GlobalSecondaryIndex);

impl crate::wire::__Wire_ for GlobalSecondaryIndex {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProvisionedThroughput {
    pub read_capacity_units: i64,
    pub write_capacity_units: i64,
}
crate::lent::lent_by_clone!([] ProvisionedThroughput);

impl crate::wire::__Wire_ for ProvisionedThroughput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_capacity_units, out);
        crate::wire::__Wire_::__enc_(&self.write_capacity_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_capacity_units: crate::wire::__Wire_::__dec_(r)?,
            write_capacity_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OnDemandThroughput {
    pub max_read_request_units: Option<i64>,
    pub max_write_request_units: Option<i64>,
}
crate::lent::lent_by_clone!([] OnDemandThroughput);

impl crate::wire::__Wire_ for OnDemandThroughput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.max_read_request_units, out);
        crate::wire::__Wire_::__enc_(&self.max_write_request_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            max_read_request_units: crate::wire::__Wire_::__dec_(r)?,
            max_write_request_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WarmThroughput {
    pub read_units_per_second: Option<i64>,
    pub write_units_per_second: Option<i64>,
}
crate::lent::lent_by_clone!([] WarmThroughput);

impl crate::wire::__Wire_ for WarmThroughput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_units_per_second, out);
        crate::wire::__Wire_::__enc_(&self.write_units_per_second, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_units_per_second: crate::wire::__Wire_::__dec_(r)?,
            write_units_per_second: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreamSpecification {
    pub stream_enabled: bool,
    pub stream_view_type: Option<String>,
}
crate::lent::lent_by_clone!([] StreamSpecification);

impl crate::wire::__Wire_ for StreamSpecification {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.stream_enabled, out);
        crate::wire::__Wire_::__enc_(&self.stream_view_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            stream_enabled: crate::wire::__Wire_::__dec_(r)?,
            stream_view_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SSESpecification {
    pub enabled: Option<bool>,
    pub sse_type: Option<String>,
    pub kms_master_key_id: Option<String>,
}
crate::lent::lent_by_clone!([] SSESpecification);

impl crate::wire::__Wire_ for SSESpecification {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.enabled, out);
        crate::wire::__Wire_::__enc_(&self.sse_type, out);
        crate::wire::__Wire_::__enc_(&self.kms_master_key_id, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            enabled: crate::wire::__Wire_::__dec_(r)?,
            sse_type: crate::wire::__Wire_::__dec_(r)?,
            kms_master_key_id: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub key: String,
    pub value: String,
}
crate::lent::lent_by_clone!([] Tag);

impl crate::wire::__Wire_ for Tag {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.key, out);
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            key: crate::wire::__Wire_::__dec_(r)?,
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VectorIndex {
    pub index_name: String,
    pub vector_attribute: crate::aws_ddb::VectorAttributeDefinition,
    pub search_schema: Option<Vec<crate::aws_ddb::SearchSchemaElement>>,
    pub projection: crate::aws_ddb::Projection,
    pub dimensions: i64,
    pub distance_function: String,
}
crate::lent::lent_by_clone!([] VectorIndex);

impl crate::wire::__Wire_ for VectorIndex {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.vector_attribute, out);
        crate::wire::__Wire_::__enc_(&self.search_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
        crate::wire::__Wire_::__enc_(&self.dimensions, out);
        crate::wire::__Wire_::__enc_(&self.distance_function, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            vector_attribute: crate::wire::__Wire_::__dec_(r)?,
            search_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
            dimensions: crate::wire::__Wire_::__dec_(r)?,
            distance_function: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VectorAttributeDefinition {
    pub attribute_name: String,
}
crate::lent::lent_by_clone!([] VectorAttributeDefinition);

impl crate::wire::__Wire_ for VectorAttributeDefinition {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_name, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_name: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchSchemaElement {
    pub attribute_name: String,
    pub search_schema_element_type: String,
}
crate::lent::lent_by_clone!([] SearchSchemaElement);

impl crate::wire::__Wire_ for SearchSchemaElement {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_name, out);
        crate::wire::__Wire_::__enc_(&self.search_schema_element_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_name: crate::wire::__Wire_::__dec_(r)?,
            search_schema_element_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTableOutput {
    pub table_description: Option<crate::aws_ddb::TableDescription>,
}
crate::lent::lent_by_clone!([] CreateTableOutput);

impl crate::wire::__Wire_ for CreateTableOutput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.table_description, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            table_description: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableDescription {
    pub attribute_definitions: Option<Vec<crate::aws_ddb::AttributeDefinition>>,
    pub table_name: Option<String>,
    pub key_schema: Option<Vec<crate::aws_ddb::KeySchemaElement>>,
    pub table_status: Option<String>,
    pub creation_date_time: Option<crate::std_time::Instant>,
    pub provisioned_throughput: Option<crate::aws_ddb::ProvisionedThroughputDescription>,
    pub table_size_bytes: Option<i64>,
    pub item_count: Option<i64>,
    pub table_arn: Option<String>,
    pub table_id: Option<String>,
    pub billing_mode_summary: Option<crate::aws_ddb::BillingModeSummary>,
    pub local_secondary_indexes: Option<Vec<crate::aws_ddb::LocalSecondaryIndexDescription>>,
    pub global_secondary_indexes: Option<Vec<crate::aws_ddb::GlobalSecondaryIndexDescription>>,
    pub stream_specification: Option<crate::aws_ddb::StreamSpecification>,
    pub latest_stream_label: Option<String>,
    pub latest_stream_arn: Option<String>,
    pub global_table_version: Option<String>,
    pub replicas: Option<Vec<crate::aws_ddb::ReplicaDescription>>,
    pub global_table_witnesses: Option<Vec<crate::aws_ddb::GlobalTableWitnessDescription>>,
    pub global_table_settings_replication_mode: Option<String>,
    pub restore_summary: Option<crate::aws_ddb::RestoreSummary>,
    pub sse_description: Option<crate::aws_ddb::SSEDescription>,
    pub archival_summary: Option<crate::aws_ddb::ArchivalSummary>,
    pub table_class_summary: Option<crate::aws_ddb::TableClassSummary>,
    pub deletion_protection_enabled: Option<bool>,
    pub on_demand_throughput: Option<crate::aws_ddb::OnDemandThroughput>,
    pub warm_throughput: Option<crate::aws_ddb::TableWarmThroughputDescription>,
    pub multi_region_consistency: Option<String>,
    pub vector_indexes: Option<Vec<crate::aws_ddb::VectorIndexDescription>>,
}
crate::lent::lent_by_clone!([] TableDescription);

impl crate::wire::__Wire_ for TableDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.attribute_definitions, out);
        crate::wire::__Wire_::__enc_(&self.table_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.table_status, out);
        crate::wire::__Wire_::__enc_(&self.creation_date_time, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput, out);
        crate::wire::__Wire_::__enc_(&self.table_size_bytes, out);
        crate::wire::__Wire_::__enc_(&self.item_count, out);
        crate::wire::__Wire_::__enc_(&self.table_arn, out);
        crate::wire::__Wire_::__enc_(&self.table_id, out);
        crate::wire::__Wire_::__enc_(&self.billing_mode_summary, out);
        crate::wire::__Wire_::__enc_(&self.local_secondary_indexes, out);
        crate::wire::__Wire_::__enc_(&self.global_secondary_indexes, out);
        crate::wire::__Wire_::__enc_(&self.stream_specification, out);
        crate::wire::__Wire_::__enc_(&self.latest_stream_label, out);
        crate::wire::__Wire_::__enc_(&self.latest_stream_arn, out);
        crate::wire::__Wire_::__enc_(&self.global_table_version, out);
        crate::wire::__Wire_::__enc_(&self.replicas, out);
        crate::wire::__Wire_::__enc_(&self.global_table_witnesses, out);
        crate::wire::__Wire_::__enc_(&self.global_table_settings_replication_mode, out);
        crate::wire::__Wire_::__enc_(&self.restore_summary, out);
        crate::wire::__Wire_::__enc_(&self.sse_description, out);
        crate::wire::__Wire_::__enc_(&self.archival_summary, out);
        crate::wire::__Wire_::__enc_(&self.table_class_summary, out);
        crate::wire::__Wire_::__enc_(&self.deletion_protection_enabled, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
        crate::wire::__Wire_::__enc_(&self.multi_region_consistency, out);
        crate::wire::__Wire_::__enc_(&self.vector_indexes, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            attribute_definitions: crate::wire::__Wire_::__dec_(r)?,
            table_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            table_status: crate::wire::__Wire_::__dec_(r)?,
            creation_date_time: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput: crate::wire::__Wire_::__dec_(r)?,
            table_size_bytes: crate::wire::__Wire_::__dec_(r)?,
            item_count: crate::wire::__Wire_::__dec_(r)?,
            table_arn: crate::wire::__Wire_::__dec_(r)?,
            table_id: crate::wire::__Wire_::__dec_(r)?,
            billing_mode_summary: crate::wire::__Wire_::__dec_(r)?,
            local_secondary_indexes: crate::wire::__Wire_::__dec_(r)?,
            global_secondary_indexes: crate::wire::__Wire_::__dec_(r)?,
            stream_specification: crate::wire::__Wire_::__dec_(r)?,
            latest_stream_label: crate::wire::__Wire_::__dec_(r)?,
            latest_stream_arn: crate::wire::__Wire_::__dec_(r)?,
            global_table_version: crate::wire::__Wire_::__dec_(r)?,
            replicas: crate::wire::__Wire_::__dec_(r)?,
            global_table_witnesses: crate::wire::__Wire_::__dec_(r)?,
            global_table_settings_replication_mode: crate::wire::__Wire_::__dec_(r)?,
            restore_summary: crate::wire::__Wire_::__dec_(r)?,
            sse_description: crate::wire::__Wire_::__dec_(r)?,
            archival_summary: crate::wire::__Wire_::__dec_(r)?,
            table_class_summary: crate::wire::__Wire_::__dec_(r)?,
            deletion_protection_enabled: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
            multi_region_consistency: crate::wire::__Wire_::__dec_(r)?,
            vector_indexes: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProvisionedThroughputDescription {
    pub last_increase_date_time: Option<crate::std_time::Instant>,
    pub last_decrease_date_time: Option<crate::std_time::Instant>,
    pub number_of_decreases_today: Option<i64>,
    pub read_capacity_units: Option<i64>,
    pub write_capacity_units: Option<i64>,
}
crate::lent::lent_by_clone!([] ProvisionedThroughputDescription);

impl crate::wire::__Wire_ for ProvisionedThroughputDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.last_increase_date_time, out);
        crate::wire::__Wire_::__enc_(&self.last_decrease_date_time, out);
        crate::wire::__Wire_::__enc_(&self.number_of_decreases_today, out);
        crate::wire::__Wire_::__enc_(&self.read_capacity_units, out);
        crate::wire::__Wire_::__enc_(&self.write_capacity_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            last_increase_date_time: crate::wire::__Wire_::__dec_(r)?,
            last_decrease_date_time: crate::wire::__Wire_::__dec_(r)?,
            number_of_decreases_today: crate::wire::__Wire_::__dec_(r)?,
            read_capacity_units: crate::wire::__Wire_::__dec_(r)?,
            write_capacity_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BillingModeSummary {
    pub billing_mode: Option<String>,
    pub last_update_to_pay_per_request_date_time: Option<crate::std_time::Instant>,
}
crate::lent::lent_by_clone!([] BillingModeSummary);

impl crate::wire::__Wire_ for BillingModeSummary {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.billing_mode, out);
        crate::wire::__Wire_::__enc_(&self.last_update_to_pay_per_request_date_time, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            billing_mode: crate::wire::__Wire_::__dec_(r)?,
            last_update_to_pay_per_request_date_time: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocalSecondaryIndexDescription {
    pub index_name: Option<String>,
    pub key_schema: Option<Vec<crate::aws_ddb::KeySchemaElement>>,
    pub projection: Option<crate::aws_ddb::Projection>,
    pub index_size_bytes: Option<i64>,
    pub item_count: Option<i64>,
    pub index_arn: Option<String>,
}
crate::lent::lent_by_clone!([] LocalSecondaryIndexDescription);

impl crate::wire::__Wire_ for LocalSecondaryIndexDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
        crate::wire::__Wire_::__enc_(&self.index_size_bytes, out);
        crate::wire::__Wire_::__enc_(&self.item_count, out);
        crate::wire::__Wire_::__enc_(&self.index_arn, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
            index_size_bytes: crate::wire::__Wire_::__dec_(r)?,
            item_count: crate::wire::__Wire_::__dec_(r)?,
            index_arn: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSecondaryIndexDescription {
    pub index_name: Option<String>,
    pub key_schema: Option<Vec<crate::aws_ddb::KeySchemaElement>>,
    pub projection: Option<crate::aws_ddb::Projection>,
    pub index_status: Option<String>,
    pub backfilling: Option<bool>,
    pub provisioned_throughput: Option<crate::aws_ddb::ProvisionedThroughputDescription>,
    pub index_size_bytes: Option<i64>,
    pub item_count: Option<i64>,
    pub index_arn: Option<String>,
    pub on_demand_throughput: Option<crate::aws_ddb::OnDemandThroughput>,
    pub warm_throughput: Option<crate::aws_ddb::GlobalSecondaryIndexWarmThroughputDescription>,
}
crate::lent::lent_by_clone!([] GlobalSecondaryIndexDescription);

impl crate::wire::__Wire_ for GlobalSecondaryIndexDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.key_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
        crate::wire::__Wire_::__enc_(&self.index_status, out);
        crate::wire::__Wire_::__enc_(&self.backfilling, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput, out);
        crate::wire::__Wire_::__enc_(&self.index_size_bytes, out);
        crate::wire::__Wire_::__enc_(&self.item_count, out);
        crate::wire::__Wire_::__enc_(&self.index_arn, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            key_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
            index_status: crate::wire::__Wire_::__dec_(r)?,
            backfilling: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput: crate::wire::__Wire_::__dec_(r)?,
            index_size_bytes: crate::wire::__Wire_::__dec_(r)?,
            item_count: crate::wire::__Wire_::__dec_(r)?,
            index_arn: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSecondaryIndexWarmThroughputDescription {
    pub read_units_per_second: Option<i64>,
    pub write_units_per_second: Option<i64>,
    pub status: Option<String>,
}
crate::lent::lent_by_clone!([] GlobalSecondaryIndexWarmThroughputDescription);

impl crate::wire::__Wire_ for GlobalSecondaryIndexWarmThroughputDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_units_per_second, out);
        crate::wire::__Wire_::__enc_(&self.write_units_per_second, out);
        crate::wire::__Wire_::__enc_(&self.status, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_units_per_second: crate::wire::__Wire_::__dec_(r)?,
            write_units_per_second: crate::wire::__Wire_::__dec_(r)?,
            status: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplicaDescription {
    pub region_name: Option<String>,
    pub replica_status: Option<String>,
    pub replica_arn: Option<String>,
    pub replica_status_description: Option<String>,
    pub replica_status_percent_progress: Option<String>,
    pub kms_master_key_id: Option<String>,
    pub provisioned_throughput_override: Option<crate::aws_ddb::ProvisionedThroughputOverride>,
    pub on_demand_throughput_override: Option<crate::aws_ddb::OnDemandThroughputOverride>,
    pub warm_throughput: Option<crate::aws_ddb::TableWarmThroughputDescription>,
    pub global_secondary_indexes: Option<Vec<crate::aws_ddb::ReplicaGlobalSecondaryIndexDescription>>,
    pub replica_inaccessible_date_time: Option<crate::std_time::Instant>,
    pub replica_table_class_summary: Option<crate::aws_ddb::TableClassSummary>,
    pub global_table_settings_replication_mode: Option<String>,
}
crate::lent::lent_by_clone!([] ReplicaDescription);

impl crate::wire::__Wire_ for ReplicaDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.region_name, out);
        crate::wire::__Wire_::__enc_(&self.replica_status, out);
        crate::wire::__Wire_::__enc_(&self.replica_arn, out);
        crate::wire::__Wire_::__enc_(&self.replica_status_description, out);
        crate::wire::__Wire_::__enc_(&self.replica_status_percent_progress, out);
        crate::wire::__Wire_::__enc_(&self.kms_master_key_id, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput_override, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput_override, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
        crate::wire::__Wire_::__enc_(&self.global_secondary_indexes, out);
        crate::wire::__Wire_::__enc_(&self.replica_inaccessible_date_time, out);
        crate::wire::__Wire_::__enc_(&self.replica_table_class_summary, out);
        crate::wire::__Wire_::__enc_(&self.global_table_settings_replication_mode, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            region_name: crate::wire::__Wire_::__dec_(r)?,
            replica_status: crate::wire::__Wire_::__dec_(r)?,
            replica_arn: crate::wire::__Wire_::__dec_(r)?,
            replica_status_description: crate::wire::__Wire_::__dec_(r)?,
            replica_status_percent_progress: crate::wire::__Wire_::__dec_(r)?,
            kms_master_key_id: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput_override: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput_override: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
            global_secondary_indexes: crate::wire::__Wire_::__dec_(r)?,
            replica_inaccessible_date_time: crate::wire::__Wire_::__dec_(r)?,
            replica_table_class_summary: crate::wire::__Wire_::__dec_(r)?,
            global_table_settings_replication_mode: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProvisionedThroughputOverride {
    pub read_capacity_units: Option<i64>,
}
crate::lent::lent_by_clone!([] ProvisionedThroughputOverride);

impl crate::wire::__Wire_ for ProvisionedThroughputOverride {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_capacity_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_capacity_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OnDemandThroughputOverride {
    pub max_read_request_units: Option<i64>,
}
crate::lent::lent_by_clone!([] OnDemandThroughputOverride);

impl crate::wire::__Wire_ for OnDemandThroughputOverride {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.max_read_request_units, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            max_read_request_units: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableWarmThroughputDescription {
    pub read_units_per_second: Option<i64>,
    pub write_units_per_second: Option<i64>,
    pub status: Option<String>,
}
crate::lent::lent_by_clone!([] TableWarmThroughputDescription);

impl crate::wire::__Wire_ for TableWarmThroughputDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.read_units_per_second, out);
        crate::wire::__Wire_::__enc_(&self.write_units_per_second, out);
        crate::wire::__Wire_::__enc_(&self.status, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            read_units_per_second: crate::wire::__Wire_::__dec_(r)?,
            write_units_per_second: crate::wire::__Wire_::__dec_(r)?,
            status: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplicaGlobalSecondaryIndexDescription {
    pub index_name: Option<String>,
    pub provisioned_throughput_override: Option<crate::aws_ddb::ProvisionedThroughputOverride>,
    pub on_demand_throughput_override: Option<crate::aws_ddb::OnDemandThroughputOverride>,
    pub warm_throughput: Option<crate::aws_ddb::GlobalSecondaryIndexWarmThroughputDescription>,
}
crate::lent::lent_by_clone!([] ReplicaGlobalSecondaryIndexDescription);

impl crate::wire::__Wire_ for ReplicaGlobalSecondaryIndexDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.provisioned_throughput_override, out);
        crate::wire::__Wire_::__enc_(&self.on_demand_throughput_override, out);
        crate::wire::__Wire_::__enc_(&self.warm_throughput, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            provisioned_throughput_override: crate::wire::__Wire_::__dec_(r)?,
            on_demand_throughput_override: crate::wire::__Wire_::__dec_(r)?,
            warm_throughput: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableClassSummary {
    pub table_class: Option<String>,
    pub last_update_date_time: Option<crate::std_time::Instant>,
}
crate::lent::lent_by_clone!([] TableClassSummary);

impl crate::wire::__Wire_ for TableClassSummary {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.table_class, out);
        crate::wire::__Wire_::__enc_(&self.last_update_date_time, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            table_class: crate::wire::__Wire_::__dec_(r)?,
            last_update_date_time: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalTableWitnessDescription {
    pub region_name: Option<String>,
    pub witness_status: Option<String>,
}
crate::lent::lent_by_clone!([] GlobalTableWitnessDescription);

impl crate::wire::__Wire_ for GlobalTableWitnessDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.region_name, out);
        crate::wire::__Wire_::__enc_(&self.witness_status, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            region_name: crate::wire::__Wire_::__dec_(r)?,
            witness_status: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RestoreSummary {
    pub source_backup_arn: Option<String>,
    pub source_table_arn: Option<String>,
    pub restore_date_time: crate::std_time::Instant,
    pub restore_in_progress: bool,
}
crate::lent::lent_by_clone!([] RestoreSummary);

impl crate::wire::__Wire_ for RestoreSummary {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.source_backup_arn, out);
        crate::wire::__Wire_::__enc_(&self.source_table_arn, out);
        crate::wire::__Wire_::__enc_(&self.restore_date_time, out);
        crate::wire::__Wire_::__enc_(&self.restore_in_progress, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            source_backup_arn: crate::wire::__Wire_::__dec_(r)?,
            source_table_arn: crate::wire::__Wire_::__dec_(r)?,
            restore_date_time: crate::wire::__Wire_::__dec_(r)?,
            restore_in_progress: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SSEDescription {
    pub status: Option<String>,
    pub sse_type: Option<String>,
    pub kms_master_key_arn: Option<String>,
    pub inaccessible_encryption_date_time: Option<crate::std_time::Instant>,
}
crate::lent::lent_by_clone!([] SSEDescription);

impl crate::wire::__Wire_ for SSEDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.status, out);
        crate::wire::__Wire_::__enc_(&self.sse_type, out);
        crate::wire::__Wire_::__enc_(&self.kms_master_key_arn, out);
        crate::wire::__Wire_::__enc_(&self.inaccessible_encryption_date_time, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            status: crate::wire::__Wire_::__dec_(r)?,
            sse_type: crate::wire::__Wire_::__dec_(r)?,
            kms_master_key_arn: crate::wire::__Wire_::__dec_(r)?,
            inaccessible_encryption_date_time: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArchivalSummary {
    pub archival_date_time: Option<crate::std_time::Instant>,
    pub archival_reason: Option<String>,
    pub archival_backup_arn: Option<String>,
}
crate::lent::lent_by_clone!([] ArchivalSummary);

impl crate::wire::__Wire_ for ArchivalSummary {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.archival_date_time, out);
        crate::wire::__Wire_::__enc_(&self.archival_reason, out);
        crate::wire::__Wire_::__enc_(&self.archival_backup_arn, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            archival_date_time: crate::wire::__Wire_::__dec_(r)?,
            archival_reason: crate::wire::__Wire_::__dec_(r)?,
            archival_backup_arn: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VectorIndexDescription {
    pub index_name: Option<String>,
    pub search_schema: Option<Vec<crate::aws_ddb::SearchSchemaElement>>,
    pub projection: Option<crate::aws_ddb::Projection>,
    pub vector_attribute: Option<crate::aws_ddb::VectorAttributeDefinition>,
    pub dimensions: Option<i64>,
    pub distance_function: Option<String>,
    pub index_status: Option<String>,
    pub backfilling: Option<bool>,
    pub index_size_bytes: Option<i64>,
    pub item_count: Option<i64>,
    pub index_arn: Option<String>,
}
crate::lent::lent_by_clone!([] VectorIndexDescription);

impl crate::wire::__Wire_ for VectorIndexDescription {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.index_name, out);
        crate::wire::__Wire_::__enc_(&self.search_schema, out);
        crate::wire::__Wire_::__enc_(&self.projection, out);
        crate::wire::__Wire_::__enc_(&self.vector_attribute, out);
        crate::wire::__Wire_::__enc_(&self.dimensions, out);
        crate::wire::__Wire_::__enc_(&self.distance_function, out);
        crate::wire::__Wire_::__enc_(&self.index_status, out);
        crate::wire::__Wire_::__enc_(&self.backfilling, out);
        crate::wire::__Wire_::__enc_(&self.index_size_bytes, out);
        crate::wire::__Wire_::__enc_(&self.item_count, out);
        crate::wire::__Wire_::__enc_(&self.index_arn, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            index_name: crate::wire::__Wire_::__dec_(r)?,
            search_schema: crate::wire::__Wire_::__dec_(r)?,
            projection: crate::wire::__Wire_::__dec_(r)?,
            vector_attribute: crate::wire::__Wire_::__dec_(r)?,
            dimensions: crate::wire::__Wire_::__dec_(r)?,
            distance_function: crate::wire::__Wire_::__dec_(r)?,
            index_status: crate::wire::__Wire_::__dec_(r)?,
            backfilling: crate::wire::__Wire_::__dec_(r)?,
            index_size_bytes: crate::wire::__Wire_::__dec_(r)?,
            item_count: crate::wire::__Wire_::__dec_(r)?,
            index_arn: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteTableInput {
    pub table_name: String,
}
crate::lent::lent_by_clone!([] DeleteTableInput);

impl crate::wire::__Wire_ for DeleteTableInput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.table_name, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            table_name: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteTableOutput {
    pub table_description: Option<crate::aws_ddb::TableDescription>,
}
crate::lent::lent_by_clone!([] DeleteTableOutput);

impl crate::wire::__Wire_ for DeleteTableOutput {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.table_description, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            table_description: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueS {
    pub value: String,
}
crate::lent::lent_by_clone!([] AttributeValueS);

impl crate::wire::__Wire_ for AttributeValueS {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueN {
    pub value: String,
}
crate::lent::lent_by_clone!([] AttributeValueN);

impl crate::wire::__Wire_ for AttributeValueN {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueB {
    pub value: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] AttributeValueB);

impl crate::wire::__Wire_ for AttributeValueB {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueSs {
    pub value: Vec<String>,
}
crate::lent::lent_by_clone!([] AttributeValueSs);

impl crate::wire::__Wire_ for AttributeValueSs {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueNs {
    pub value: Vec<String>,
}
crate::lent::lent_by_clone!([] AttributeValueNs);

impl crate::wire::__Wire_ for AttributeValueNs {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueBs {
    pub value: Vec<crate::std_core_bytes::Bytes>,
}
crate::lent::lent_by_clone!([] AttributeValueBs);

impl crate::wire::__Wire_ for AttributeValueBs {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueM {
    pub value: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
}
crate::lent::lent_by_clone!([] AttributeValueM);

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueL {
    pub value: Vec<crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>,
}
crate::lent::lent_by_clone!([] AttributeValueL);

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueBool {
    pub value: bool,
}
crate::lent::lent_by_clone!([] AttributeValueBool);

impl crate::wire::__Wire_ for AttributeValueBool {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeValueNull {
    pub value: bool,
}
crate::lent::lent_by_clone!([] AttributeValueNull);

impl crate::wire::__Wire_ for AttributeValueNull {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub type AttributeValue = crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>;

/// Factories for the host: one per arm of the union [platform-factory].
impl AttributeValue {
    pub fn s(value: crate::aws_ddb::AttributeValueS) -> Self {
        crate::unions::Union10::U1(value)
    }
    pub fn n(value: crate::aws_ddb::AttributeValueN) -> Self {
        crate::unions::Union10::U2(value)
    }
    pub fn b(value: crate::aws_ddb::AttributeValueB) -> Self {
        crate::unions::Union10::U3(value)
    }
    pub fn ss(value: crate::aws_ddb::AttributeValueSs) -> Self {
        crate::unions::Union10::U4(value)
    }
    pub fn ns(value: crate::aws_ddb::AttributeValueNs) -> Self {
        crate::unions::Union10::U5(value)
    }
    pub fn bs(value: crate::aws_ddb::AttributeValueBs) -> Self {
        crate::unions::Union10::U6(value)
    }
    pub fn m(value: crate::aws_ddb::AttributeValueM) -> Self {
        crate::unions::Union10::U7(value)
    }
    pub fn l(value: crate::aws_ddb::AttributeValueL) -> Self {
        crate::unions::Union10::U8(value)
    }
    pub fn bool(value: crate::aws_ddb::AttributeValueBool) -> Self {
        crate::unions::Union10::U9(value)
    }
    pub fn null(value: crate::aws_ddb::AttributeValueNull) -> Self {
        crate::unions::Union10::U10(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DdbError {
    pub code: String,
    pub message: String,
    pub status: i32,
    pub request_id: Option<String>,
    pub item: Option<crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    pub throttling_reasons: Option<Vec<crate::aws_ddb::ThrottlingReason>>,
}
crate::lent::lent_by_clone!([] DdbError);

pub type DdbFailure = crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>;

/// Factories for the host: one per arm of the union [platform-factory].
impl DdbFailure {
    pub fn ddb_error(value: crate::aws_ddb::DdbError) -> Self {
        crate::unions::Union2::U1(value)
    }
    pub fn aws_error(value: crate::aws::AwsError) -> Self {
        crate::unions::Union2::U2(value)
    }
}

pub trait __Stateless_Ddb_: Send + Sync {
    fn get_item(&self, input: crate::aws_ddb::GetItemInput, reply: crate::scheduler::SalvoReply);
    fn put_item(&self, input: crate::aws_ddb::PutItemInput, reply: crate::scheduler::SalvoReply);
    fn delete_item(&self, input: crate::aws_ddb::DeleteItemInput, reply: crate::scheduler::SalvoReply);
    fn query(&self, input: crate::aws_ddb::QueryInput, reply: crate::scheduler::SalvoReply);
    fn create_table(&self, input: crate::aws_ddb::CreateTableInput, reply: crate::scheduler::SalvoReply);
    fn delete_table(&self, input: crate::aws_ddb::DeleteTableInput, reply: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Ddb_: Send {
    fn get_item(&mut self, input: crate::aws_ddb::GetItemInput, reply: crate::scheduler::SalvoReply);
    fn put_item(&mut self, input: crate::aws_ddb::PutItemInput, reply: crate::scheduler::SalvoReply);
    fn delete_item(&mut self, input: crate::aws_ddb::DeleteItemInput, reply: crate::scheduler::SalvoReply);
    fn query(&mut self, input: crate::aws_ddb::QueryInput, reply: crate::scheduler::SalvoReply);
    fn create_table(&mut self, input: crate::aws_ddb::CreateTableInput, reply: crate::scheduler::SalvoReply);
    fn delete_table(&mut self, input: crate::aws_ddb::DeleteTableInput, reply: crate::scheduler::SalvoReply);
}

pub struct Ddb {
    inner: __Inner_Ddb_,
}

pub enum __Inner_Ddb_ {
    Shared(std::sync::Arc<dyn __Stateless_Ddb_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ddb_>>),
}

impl Clone for Ddb {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Ddb_::Shared(h) => __Inner_Ddb_::Shared(h.clone()),
            __Inner_Ddb_::Locked(h) => __Inner_Ddb_::Locked(h.clone()),
        } }
    }
}

impl Ddb {
    pub fn shared<__H_: __Stateless_Ddb_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ddb_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Ddb_>) -> Self {
        Self { inner: __Inner_Ddb_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Ddb_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ddb_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ddb_>>) -> Self {
        Self { inner: __Inner_Ddb_::Locked(inner) }
    }
    pub fn get_item(&self, input: crate::aws_ddb::GetItemInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.get_item(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().get_item(input, reply),
        }
    }
    pub fn put_item(&self, input: crate::aws_ddb::PutItemInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.put_item(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().put_item(input, reply),
        }
    }
    pub fn delete_item(&self, input: crate::aws_ddb::DeleteItemInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.delete_item(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().delete_item(input, reply),
        }
    }
    pub fn query(&self, input: crate::aws_ddb::QueryInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.query(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().query(input, reply),
        }
    }
    pub fn create_table(&self, input: crate::aws_ddb::CreateTableInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.create_table(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().create_table(input, reply),
        }
    }
    pub fn delete_table(&self, input: crate::aws_ddb::DeleteTableInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ddb_::Shared(h) => h.delete_table(input, reply),
            __Inner_Ddb_::Locked(h) => h.lock().unwrap().delete_table(input, reply),
        }
    }
}
crate::lent::lent_by_clone!([] Ddb);

pub trait __Stateless_DdbCalls_: Send + Sync {
    fn calls(&self) -> Vec<String>;
}

pub trait __Stateful_DdbCalls_: Send {
    fn calls(&mut self) -> Vec<String>;
}

pub struct DdbCalls {
    inner: __Inner_DdbCalls_,
}

pub enum __Inner_DdbCalls_ {
    Shared(std::sync::Arc<dyn __Stateless_DdbCalls_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_DdbCalls_>>),
}

impl Clone for DdbCalls {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_DdbCalls_::Shared(h) => __Inner_DdbCalls_::Shared(h.clone()),
            __Inner_DdbCalls_::Locked(h) => __Inner_DdbCalls_::Locked(h.clone()),
        } }
    }
}

impl DdbCalls {
    pub fn shared<__H_: __Stateless_DdbCalls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_DdbCalls_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_DdbCalls_>) -> Self {
        Self { inner: __Inner_DdbCalls_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_DdbCalls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_DdbCalls_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_DdbCalls_>>) -> Self {
        Self { inner: __Inner_DdbCalls_::Locked(inner) }
    }
    pub fn calls(&self) -> Vec<String> {
        match &self.inner {
            __Inner_DdbCalls_::Shared(h) => h.calls(),
            __Inner_DdbCalls_::Locked(h) => h.lock().unwrap().calls(),
        }
    }
}
crate::lent::lent_by_clone!([] DdbCalls);

pub struct FakeDdb {
    recorded: Vec<String>,
}
crate::lent::lent_by_ref!([] FakeDdb);

impl FakeDdb {
    pub fn new() -> Self {
        Self {
            recorded: vec![]
        }
    }
}

impl crate::aws_ddb::__Stateful_Ddb_ for FakeDdb {
    fn get_item(&mut self, input: crate::aws_ddb::GetItemInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("get_item"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::GetItemOutput>(crate::aws_ddb::GetItemOutput { item: None, consumed_capacity: None }))));
    }
    fn put_item(&mut self, input: crate::aws_ddb::PutItemInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("put_item"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::PutItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::PutItemOutput>(crate::aws_ddb::PutItemOutput { attributes: None, consumed_capacity: None, item_collection_metrics: None }))));
    }
    fn delete_item(&mut self, input: crate::aws_ddb::DeleteItemInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("delete_item"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::DeleteItemOutput>(crate::aws_ddb::DeleteItemOutput { attributes: None, consumed_capacity: None, item_collection_metrics: None }))));
    }
    fn query(&mut self, input: crate::aws_ddb::QueryInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("query"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::QueryOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(crate::unions::Union2::U2(crate::aws::AwsError { code: String::from("NotStubbed"), message: String::from("FakeDdb cannot answer query") }))))));
    }
    fn create_table(&mut self, input: crate::aws_ddb::CreateTableInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("create_table"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::CreateTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::CreateTableOutput>(crate::aws_ddb::CreateTableOutput { table_description: None }))));
    }
    fn delete_table(&mut self, input: crate::aws_ddb::DeleteTableInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("delete_table"));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::DeleteTableOutput>(crate::aws_ddb::DeleteTableOutput { table_description: None }))));
    }
}

impl crate::aws_ddb::__Stateful_DdbCalls_ for FakeDdb {
    fn calls(&mut self) -> Vec<String> {
        return (self.recorded).clone();
    }
}
