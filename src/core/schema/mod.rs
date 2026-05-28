//! Schema Module - Ontology Definition and Compilation
//!
//! Core concepts:
//! - OntoSchema: Complete world model definition
//! - OntoClass: Concept/class with attributes
//! - OntoRelation: Relationships between classes
//! - OntoFunction: Action functions bound to entities
//! - OntoAxiom: Business rules and constraints

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use anyhow::Result;

// ============================================================================
// Core Schema Types
// ============================================================================

/// Ontology Schema - The complete rule book of world model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntoSchema {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub classes: HashMap<String, OntoClass>,
    pub relations: HashMap<String, OntoRelation>,
    pub functions: HashMap<String, OntoFunction>,
    pub axioms: Vec<OntoAxiom>,
    pub permissions: Vec<PermissionRule>,
    pub time_series_defs: Vec<TimeSeriesDef>,
    pub vector_index_defs: Vec<VectorIndexDef>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl OntoSchema {
    pub fn new(name: &str, version: &str) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: name.to_string(),
            version: version.to_string(),
            classes: HashMap::new(),
            relations: HashMap::new(),
            functions: HashMap::new(),
            axioms: vec![],
            permissions: vec![],
            time_series_defs: vec![],
            vector_index_defs: vec![],
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_class(&mut self, class: OntoClass) {
        self.classes.insert(class.name.clone(), class);
        self.updated_at = Utc::now();
    }

    pub fn add_relation(&mut self, relation: OntoRelation) {
        self.relations.insert(relation.name.clone(), relation);
        self.updated_at = Utc::now();
    }

    pub fn add_function(&mut self, function: OntoFunction) {
        self.functions.insert(function.name.clone(), function);
        self.updated_at = Utc::now();
    }
}

/// Ontology Class - Represents a concept in the world model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntoClass {
    pub id: String,  // e.g., "telecom.customer"
    pub name: String,  // e.g., "客户"
    pub description: String,
    pub attributes: Vec<AttributeDef>,
    pub temporal: bool,
    pub action_functions: Vec<String>,
    pub parent: Option<String>,  // Inheritance
}

impl OntoClass {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            description: String::new(),
            attributes: vec![],
            temporal: false,
            action_functions: vec![],
            parent: None,
        }
    }

    pub fn with_attributes(mut self, attrs: Vec<AttributeDef>) -> Self {
        self.attributes = attrs;
        self
    }

    pub fn with_temporal(mut self) -> Self {
        self.temporal = true;
        self
    }

    pub fn with_parent(mut self, parent: &str) -> Self {
        self.parent = Some(parent.to_string());
        self
    }

    pub fn with_action(mut self, func_name: &str) -> Self {
        self.action_functions.push(func_name.to_string());
        self
    }
}

/// Attribute Definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttributeDef {
    pub name: String,
    pub attr_type: AttributeType,
    pub nullable: bool,
    pub default_value: Option<serde_json::Value>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttributeType {
    String,
    Integer,
    Float,
    Boolean,
    DateTime,
    UUID,
    Enum(Vec<String>),
    Vector(usize),  // Dimension for vector type
    Nested(String),  // JSON schema name
}

/// Ontology Relation - Relationship between classes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntoRelation {
    pub id: String,  // e.g., "telecom.owns_device"
    pub name: String,  // e.g., "拥有设备"
    pub source_class: String,
    pub target_class: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub aggregation_rule: Option<AggregationRule>,
    pub temporal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregationRule {
    pub agg_type: AggregationType,
    pub source_attr: String,
    pub time_window: Option<TimeWindow>,
    pub group_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AggregationType {
    SUM, AVG, MAX, MIN, COUNT, MEDIAN, P90, P99
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeWindow {
    pub granularity: TimeGranularity,
    pub size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TimeGranularity {
    YEAR, MONTH, DAY, HOUR, MINUTE
}

/// Ontology Function - Action function bound to entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntoFunction {
    pub id: String,
    pub name: String,
    pub description: String,
    pub input_attrs: Vec<String>,
    pub conditions: Vec<Condition>,
    pub body: FunctionBody,
    pub targets: Vec<String>,  // Target entity IDs to update
    pub uses_llm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    pub attribute: String,
    pub operator: ConditionOperator,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConditionOperator {
    EQ, NE, GT, GTE, LT, LTE, IN, NOT_IN, LIKE, IS_NULL, IS_NOT_NULL
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionBody {
    pub func_type: FunctionType,
    pub code: Option<String>,
    pub llm_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FunctionType {
    Builtin,      // Predefined functions
    Custom,       // User-defined code
    LLMDecision,  // LLM-based decision
}

/// Ontology Axiom - Business rules and constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntoAxiom {
    pub id: String,
    pub name: String,
    pub description: String,
    pub constraint: Constraint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constraint {
    pub constraint_type: ConstraintType,
    pub expression: String,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConstraintType {
    Invariant,    // Must always hold
    Precondition, // Must hold before operation
    Postcondition, // Must hold after operation
}

// ============================================================================
// Permission Model
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRule {
    pub id: Uuid,
    pub target_class: String,
    pub effect: PermissionEffect,
    pub principals: Vec<Principal>,
    pub conditions: Vec<Condition>,
    pub attributes_scope: Vec<String>,
    pub row_filter: Option<RowFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PermissionEffect {
    Allow, Deny
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Principal {
    User(Uuid),
    Role(String),
    Tenant(Uuid),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowFilter {
    pub attribute: String,
    pub operator: ConditionOperator,
    pub value: serde_json::Value,
}

// ============================================================================
// Time Series Definition
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesDef {
    pub entity_class: String,
    pub start_time_attr: String,
    pub end_time_attr: Option<String>,
    pub granularity: TimeGranularity,
    pub aggregation_type: AggregationType,
    pub value_field: String,
    pub group_by: Vec<String>,
}

// ============================================================================
// Vector Index Definition
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorIndexDef {
    pub entity_class: String,
    pub attribute: String,
    pub index_type: VectorIndexType,
    pub dimension: usize,
    pub metric: MetricType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VectorIndexType {
    HNSW,
    FLAT,
    IVF,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    Cosine,
    Dot,
    Euclidean,
}

// ============================================================================
// Schema Registry
// ============================================================================

pub struct SchemaRegistry {
    schemas: RwLock<HashMap<String, OntoSchema>>,
}

impl SchemaRegistry {
    pub fn new() -> Self {
        Self {
            schemas: RwLock::new(HashMap::new()),
        }
    }

    pub fn register(&self, schema: OntoSchema) {
        let mut schemas = self.schemas.write();
        schemas.insert(schema.name.clone(), schema);
    }

    pub fn get(&self, name: &str) -> Option<OntoSchema> {
        let schemas = self.schemas.read();
        schemas.get(name).cloned()
    }

    pub fn list(&self) -> Vec<String> {
        let schemas = self.schemas.read();
        schemas.keys().cloned().collect()
    }
}

// ============================================================================
// Schema Compiler
// ============================================================================

pub struct SchemaCompiler {
    schema: OntoSchema,
}

impl SchemaCompiler {
    pub fn new(schema: OntoSchema) -> Self {
        Self { schema }
    }

    /// Compile schema into executable artifacts
    pub fn compile(&self) -> CompileOutput {
        CompileOutput {
            ddl_sql: self.generate_ddl(),
            api_spec: self.generate_api_spec(),
            typescript_types: self.generate_ts_types(),
            permission_checks: self.generate_auth_checks(),
            causal_rules: self.generate_causal_rules(),
        }
    }

    fn generate_ddl(&self) -> String {
        let mut ddl = String::new();
        ddl.push_str("-- Generated DDL for AbutionGraph Ontology\n\n");

        for (id, class) in &self.schema.classes {
            ddl.push_str(&format!("-- Class: {}\n", id));
            ddl.push_str(&format!("CREATE TABLE {} (\n", id.replace('.', "_")));
            ddl.push_str("    id UUID PRIMARY KEY,\n");
            ddl.push_str("    created_at TIMESTAMP,\n");
            ddl.push_str("    updated_at TIMESTAMP,\n");

            for attr in &class.attributes {
                let sql_type = match &attr.attr_type {
                    AttributeType::String => "TEXT",
                    AttributeType::Integer => "BIGINT",
                    AttributeType::Float => "DOUBLE",
                    AttributeType::Boolean => "BOOLEAN",
                    AttributeType::DateTime => "TIMESTAMP",
                    AttributeType::UUID => "UUID",
                    AttributeType::Enum(_) => "TEXT",
                    AttributeType::Vector(dim) => &format!("VECTOR({})", dim),
                    AttributeType::Nested(_) => "JSONB",
                };
                let nullable = if attr.nullable { "" } else { " NOT NULL" };
                ddl.push_str(&format!("    {} {}{},\n", attr.name, sql_type, nullable));
            }

            if class.temporal {
                ddl.push_str("    temporal_states JSONB,\n");
            }
            ddl.push_str("    _schema_version VARCHAR(50)\n");
            ddl.push_str(");\n\n");
        }

        for (id, rel) in &self.schema.relations {
            ddl.push_str(&format!("-- Relation: {}\n", id));
            let table_name = id.replace('.', "_");
            ddl.push_str(&format!("CREATE TABLE {} (\n", table_name));
            ddl.push_str("    id UUID PRIMARY KEY,\n");
            ddl.push_str(&format!("    source_id UUID REFERENCES {}(id),\n", rel.source_class.replace('.', "_")));
            ddl.push_str(&format!("    target_id UUID REFERENCES {}(id),\n", rel.target_class.replace('.', "_")));

            for (key, value) in &rel.properties {
                ddl.push_str(&format!("    {} JSONB,\n", key));
            }
            ddl.push_str(");\n\n");
        }

        ddl
    }

    fn generate_api_spec(&self) -> ApiSpec {
        let mut endpoints = Vec::new();

        for (id, class) in &self.schema.classes {
            let class_name = id.replace('.', "_");

            endpoints.push(ApiEndpoint {
                method: "POST".to_string(),
                path: format!("/api/v1/{}", class_name),
                handler: format!("create_{}", class_name),
                description: format!("Create {} entity", class.name),
            });

            endpoints.push(ApiEndpoint {
                method: "GET".to_string(),
                path: format!("/api/v1/{}", class_name),
                handler: format!("list_{}", class_name),
                description: format!("List {} entities", class.name),
            });

            endpoints.push(ApiEndpoint {
                method: "GET".to_string(),
                path: format!("/api/v1/{}/{{id}}", class_name),
                handler: format!("get_{}", class_name),
                description: format!("Get {} by ID", class.name),
            });

            endpoints.push(ApiEndpoint {
                method: "PUT".to_string(),
                path: format!("/api/v1/{}/{{id}}", class_name),
                handler: format!("update_{}", class_name),
                description: format!("Update {} entity", class.name),
            });

            endpoints.push(ApiEndpoint {
                method: "DELETE".to_string(),
                path: format!("/api/v1/{}/{{id}}", class_name),
                handler: format!("delete_{}", class_name),
                description: format!("Delete {} entity", class.name),
            });

            if self.schema.time_series_defs.iter().any(|ts| ts.entity_class == *id) {
                endpoints.push(ApiEndpoint {
                    method: "GET".to_string(),
                    path: format!("/api/v1/{}/{{id}}/temporal", class_name),
                    handler: format!("get_{}_temporal", class_name),
                    description: format!("Get {} temporal states", class.name),
                });
            }
        }

        ApiSpec { endpoints }
    }

    fn generate_ts_types(&self) -> String {
        let mut ts = String::from("// Generated TypeScript types\n\n");

        for (id, class) in &self.schema.classes {
            let struct_name = to_upper_camel(id.replace('.', "_"));
            ts.push_str(&format!("export interface {} {{\n", struct_name));

            ts.push_str("    id: string;\n");
            ts.push_str("    createdAt: Date;\n");
            ts.push_str("    updatedAt: Date;\n");

            for attr in &class.attributes {
                let ts_type = match &attr.attr_type {
                    AttributeType::String => "string",
                    AttributeType::Integer => "number",
                    AttributeType::Float => "number",
                    AttributeType::Boolean => "boolean",
                    AttributeType::DateTime => "Date",
                    AttributeType::UUID => "string",
                    AttributeType::Enum(values) => &format!("'{}'", values.join("' | '")),
                    AttributeType::Vector(_) => "number[]",
                    AttributeType::Nested(_) => "Record<string, any>",
                };
                ts.push_str(&format!("    {}: {};\n", to_lower_camel(&attr.name), ts_type));
            }

            if class.temporal {
                ts.push_str("    temporalStates?: TemporalState[];\n");
            }

            ts.push_str("}\n\n");
        }

        ts
    }

    fn generate_auth_checks(&self) -> Vec<AuthCheck> {
        self.schema.permissions.iter().map(|p| {
            AuthCheck {
                rule_id: p.id.to_string(),
                target_class: p.target_class.clone(),
                effect: p.effect.clone(),
                attributes: p.attributes_scope.clone(),
            }
        }).collect()
    }

    fn generate_causal_rules(&self) -> Vec<CausalRule> {
        let mut rules = Vec::new();

        for (id, func) in &self.schema.functions {
            rules.push(CausalRule {
                function_id: id.clone(),
                triggers: func.conditions.iter().map(|c| c.attribute.clone()).collect(),
                targets: func.targets.clone(),
                causal_type: if func.uses_llm { "LLM_DECISION" } else { "DETERMINISTIC" }.to_string(),
            });
        }

        rules
    }
}

pub struct CompileOutput {
    pub ddl_sql: String,
    pub api_spec: ApiSpec,
    pub typescript_types: String,
    pub permission_checks: Vec<AuthCheck>,
    pub causal_rules: Vec<CausalRule>,
}

#[derive(Debug, Clone)]
pub struct ApiSpec {
    pub endpoints: Vec<ApiEndpoint>,
}

#[derive(Debug, Clone)]
pub struct ApiEndpoint {
    pub method: String,
    pub path: String,
    pub handler: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct AuthCheck {
    pub rule_id: String,
    pub target_class: String,
    pub effect: PermissionEffect,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CausalRule {
    pub function_id: String,
    pub triggers: Vec<String>,
    pub targets: Vec<String>,
    pub causal_type: String,
}

// ============================================================================
// Helper Functions
// ============================================================================

fn to_upper_camel(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect()
}

fn to_lower_camel(s: &str) -> String {
    let words: Vec<&str> = s.split('_').collect();
    if words.is_empty() {
        return String::new();
    }
    let first = words[0].to_lowercase();
    let rest = words[1..].iter().map(|word| to_upper_camel(word)).collect::<String>();
    format!("{}{}", first, rest)
}
