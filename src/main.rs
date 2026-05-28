//! AbutionGraph MVP - Main Entry Point
//!
//! Telecom Business Scenario Demo

mod core;

use uuid::Uuid;
use chrono::{Utc, Duration};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use rand::Rng;
use tracing::{info, warn, error};

// Import core modules
use core::{
    schema::{
        OntoSchema, OntoClass, OntoRelation, OntoFunction, AttributeDef, AttributeType,
        AggregationRule, AggregationType, Condition, ConditionOperator, FunctionBody, FunctionType,
        SchemaRegistry, SchemaCompiler,
    },
    graph::{GraphStore, Entity, Edge, TraverseDirection},
    temporal::{TemporalEngine, TimeGranularity},
    action::{ActionEngine, TriggerEvent},
    causal::CausalEngine,
    auth::AuthEngine,
    fusion::GlobalFusionEngine,
    olap::OlapEngine,
    ingest::IngestLayer,
};

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    info!("===========================================");
    info!("AbutionGraph MVP - Telecom Business Demo");
    info!("===========================================");

    // Create AbutionGraph instance with telecom schema
    let (graph, schema) = create_telecom_graph();

    // Run demonstrations
    demo_graph_operations(&graph);
    demo_temporal_aggregation(&graph);
    demo_action_functions(&graph);
    demo_causal_tracking(&graph);
    demo_fusion_engine(&graph);
    demo_olap_engine(&graph);
    demo_schema_compiler(&schema);

    info!("===========================================");
    info!("Demo completed successfully!");
    info!("===========================================");
}

// ============================================================================
// Telecom Ontology Definition
// ============================================================================

pub struct TelecomOntology;

impl TelecomOntology {
    pub fn define() -> OntoSchema {
        let mut schema = OntoSchema::new("telecom_ontology", "1.0.0");

        // =====================================================================
        // Classes (Concepts)
        // =====================================================================

        // Customer - telecom customer
        schema.add_class(OntoClass::new("telecom.customer", "客户")
            .with_attributes(vec![
                AttributeDef {
                    name: "name".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Customer name".to_string(),
                },
                AttributeDef {
                    name: "phone_number".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Primary phone number".to_string(),
                },
                AttributeDef {
                    name: "credit_score".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: true,
                    default_value: Some(serde_json::json!(700)),
                    description: "Credit score for service approval".to_string(),
                },
                AttributeDef {
                    name: "balance".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: false,
                    default_value: Some(serde_json::json!(0.0)),
                    description: "Account balance".to_string(),
                },
                AttributeDef {
                    name: "risk_score".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: true,
                    default_value: Some(serde_json::json!(0.0)),
                    description: "Fraud risk score".to_string(),
                },
            ])
            .with_action("telecom.check_balance")
            .with_action("telecom.risk_alert")
        );

        // Account
        schema.add_class(OntoClass::new("telecom.account", "账户")
            .with_attributes(vec![
                AttributeDef {
                    name: "account_number".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Account number".to_string(),
                },
                AttributeDef {
                    name: "account_type".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "prepaid".to_string(),
                        "postpaid".to_string(),
                    ]),
                    nullable: false,
                    default_value: None,
                    description: "Account type".to_string(),
                },
                AttributeDef {
                    name: "status".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "active".to_string(),
                        "suspended".to_string(),
                        "closed".to_string(),
                    ]),
                    nullable: false,
                    default_value: Some(serde_json::json!("active")),
                    description: "Account status".to_string(),
                },
            ])
        );

        // Device
        schema.add_class(OntoClass::new("telecom.device", "设备")
            .with_attributes(vec![
                AttributeDef {
                    name: "imei".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Device IMEI".to_string(),
                },
                AttributeDef {
                    name: "device_type".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "smartphone".to_string(),
                        "tablet".to_string(),
                        "iot".to_string(),
                    ]),
                    nullable: false,
                    default_value: None,
                    description: "Type of device".to_string(),
                },
            ])
        );

        // Plan (Service Plan)
        schema.add_class(OntoClass::new("telecom.plan", "套餐")
            .with_attributes(vec![
                AttributeDef {
                    name: "plan_name".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Plan name".to_string(),
                },
                AttributeDef {
                    name: "monthly_fee".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: false,
                    default_value: None,
                    description: "Monthly fee".to_string(),
                },
                AttributeDef {
                    name: "data_quota_mb".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: false,
                    default_value: Some(serde_json::json!(1024)),
                    description: "Monthly data quota in MB".to_string(),
                },
                AttributeDef {
                    name: "voice_quota_minutes".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: false,
                    default_value: Some(serde_json::json!(1000)),
                    description: "Monthly voice quota in minutes".to_string(),
                },
            ])
        );

        // CellTower
        schema.add_class(OntoClass::new("telecom.cell_tower", "基站")
            .with_temporal()
            .with_attributes(vec![
                AttributeDef {
                    name: "tower_id".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Tower identifier".to_string(),
                },
                AttributeDef {
                    name: "latitude".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: false,
                    default_value: None,
                    description: "Latitude".to_string(),
                },
                AttributeDef {
                    name: "longitude".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: false,
                    default_value: None,
                    description: "Longitude".to_string(),
                },
                AttributeDef {
                    name: "capacity".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: false,
                    default_value: Some(serde_json::json!(1000)),
                    description: "Max concurrent connections".to_string(),
                },
            ])
        );

        // CallRecord
        schema.add_class(OntoClass::new("telecom.call_record", "通话记录")
            .with_temporal()
            .with_attributes(vec![
                AttributeDef {
                    name: "caller_number".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Caller phone number".to_string(),
                },
                AttributeDef {
                    name: "callee_number".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Callee phone number".to_string(),
                },
                AttributeDef {
                    name: "duration_seconds".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: false,
                    default_value: Some(serde_json::json!(0)),
                    description: "Call duration in seconds".to_string(),
                },
                AttributeDef {
                    name: "call_type".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "voice".to_string(),
                        "video".to_string(),
                        "voicemail".to_string(),
                    ]),
                    nullable: false,
                    default_value: Some(serde_json::json!("voice")),
                    description: "Type of call".to_string(),
                },
            ])
        );

        // DataUsage
        schema.add_class(OntoClass::new("telecom.data_usage", "流量使用")
            .with_temporal()
            .with_attributes(vec![
                AttributeDef {
                    name: "phone_number".to_string(),
                    attr_type: AttributeType::String,
                    nullable: false,
                    default_value: None,
                    description: "Phone number".to_string(),
                },
                AttributeDef {
                    name: "bytes_used".to_string(),
                    attr_type: AttributeType::Integer,
                    nullable: false,
                    default_value: Some(serde_json::json!(0)),
                    description: "Data used in bytes".to_string(),
                },
                AttributeDef {
                    name: "apn".to_string(),
                    attr_type: AttributeType::String,
                    nullable: true,
                    default_value: None,
                    description: "Access Point Name".to_string(),
                },
            ])
        );

        // Order
        schema.add_class(OntoClass::new("telecom.order", "订单")
            .with_attributes(vec![
                AttributeDef {
                    name: "order_type".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "new_subscription".to_string(),
                        "plan_change".to_string(),
                        "device_purchase".to_string(),
                        "recharge".to_string(),
                    ]),
                    nullable: false,
                    default_value: None,
                    description: "Type of order".to_string(),
                },
                AttributeDef {
                    name: "amount".to_string(),
                    attr_type: AttributeType::Float,
                    nullable: false,
                    default_value: Some(serde_json::json!(0.0)),
                    description: "Order amount".to_string(),
                },
                AttributeDef {
                    name: "status".to_string(),
                    attr_type: AttributeType::Enum(vec![
                        "pending".to_string(),
                        "approved".to_string(),
                        "rejected".to_string(),
                        "completed".to_string(),
                    ]),
                    nullable: false,
                    default_value: Some(serde_json::json!("pending")),
                    description: "Order status".to_string(),
                },
            ])
            .with_action("telecom.approve_order")
        );

        // =====================================================================
        // Relations
        // =====================================================================

        schema.add_relation(OntoRelation {
            id: "telecom.owns_account".to_string(),
            name: "拥有账户".to_string(),
            source_class: "telecom.customer".to_string(),
            target_class: "telecom.account".to_string(),
            properties: HashMap::new(),
            aggregation_rule: None,
            temporal: false,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.uses_device".to_string(),
            name: "使用设备".to_string(),
            source_class: "telecom.customer".to_string(),
            target_class: "telecom.device".to_string(),
            properties: HashMap::new(),
            aggregation_rule: None,
            temporal: true,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.subscribes_plan".to_string(),
            name: "订阅套餐".to_string(),
            source_class: "telecom.account".to_string(),
            target_class: "telecom.plan".to_string(),
            properties: HashMap::new(),
            aggregation_rule: Some(AggregationRule {
                agg_type: AggregationType::SUM,
                source_attr: "monthly_fee".to_string(),
                time_window: Some(core::schema::TimeWindow {
                    granularity: TimeGranularity::MONTH,
                    size: 1,
                }),
                group_by: vec![],
            }),
            temporal: false,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.connects_to_tower".to_string(),
            name: "连接基站".to_string(),
            source_class: "telecom.device".to_string(),
            target_class: "telecom.cell_tower".to_string(),
            properties: HashMap::new(),
            aggregation_rule: None,
            temporal: true,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.makes_call".to_string(),
            name: "发起通话".to_string(),
            source_class: "telecom.customer".to_string(),
            target_class: "telecom.call_record".to_string(),
            properties: HashMap::new(),
            aggregation_rule: Some(AggregationRule {
                agg_type: AggregationType::SUM,
                source_attr: "duration_seconds".to_string(),
                time_window: Some(core::schema::TimeWindow {
                    granularity: TimeGranularity::DAY,
                    size: 1,
                }),
                group_by: vec!["call_type".to_string()],
            }),
            temporal: true,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.uses_data".to_string(),
            name: "使用流量".to_string(),
            source_class: "telecom.customer".to_string(),
            target_class: "telecom.data_usage".to_string(),
            properties: HashMap::new(),
            aggregation_rule: Some(AggregationRule {
                agg_type: AggregationType::SUM,
                source_attr: "bytes_used".to_string(),
                time_window: Some(core::schema::TimeWindow {
                    granularity: TimeGranularity::DAY,
                    size: 1,
                }),
                group_by: vec!["apn".to_string()],
            }),
            temporal: true,
        });

        schema.add_relation(OntoRelation {
            id: "telecom.places_order".to_string(),
            name: "下单".to_string(),
            source_class: "telecom.customer".to_string(),
            target_class: "telecom.order".to_string(),
            properties: HashMap::new(),
            aggregation_rule: None,
            temporal: true,
        });

        // =====================================================================
        // Functions (Action Functions)
        // =====================================================================

        schema.add_function(OntoFunction {
            id: "telecom.check_balance".to_string(),
            name: "余额检查".to_string(),
            description: "Check if account balance is sufficient".to_string(),
            input_attrs: vec!["balance".to_string(), "threshold".to_string()],
            conditions: vec![],
            body: FunctionBody {
                func_type: FunctionType::Builtin,
                code: None,
                llm_prompt: None,
            },
            targets: vec![],
            uses_llm: false,
        });

        schema.add_function(OntoFunction {
            id: "telecom.calculate_charges".to_string(),
            name: "费用计算".to_string(),
            description: "Calculate charges for usage".to_string(),
            input_attrs: vec!["duration".to_string(), "data_mb".to_string()],
            conditions: vec![],
            body: FunctionBody {
                func_type: FunctionType::Builtin,
                code: None,
                llm_prompt: None,
            },
            targets: vec![],
            uses_llm: false,
        });

        schema.add_function(OntoFunction {
            id: "telecom.risk_score".to_string(),
            name: "风险评分".to_string(),
            description: "Calculate fraud risk score".to_string(),
            input_attrs: vec!["late_payments".to_string(), "debt_ratio".to_string()],
            conditions: vec![],
            body: FunctionBody {
                func_type: FunctionType::Builtin,
                code: None,
                llm_prompt: None,
            },
            targets: vec![],
            uses_llm: false,
        });

        schema.add_function(OntoFunction {
            id: "telecom.approve_order".to_string(),
            name: "订单审批".to_string(),
            description: "Approve or reject order based on credit score".to_string(),
            input_attrs: vec!["credit_score".to_string(), "amount".to_string()],
            conditions: vec![
                Condition {
                    attribute: "order_type".to_string(),
                    operator: ConditionOperator::IN,
                    value: serde_json::json!(["new_subscription", "plan_change"]),
                },
            ],
            body: FunctionBody {
                func_type: FunctionType::LLMDecision,
                code: None,
                llm_prompt: Some("Based on customer credit score and order amount, decide whether to approve or reject. Credit score >= 650 and amount <= 1000 should be approved.".to_string()),
            },
            targets: vec!["telecom.order.status".to_string()],
            uses_llm: true,
        });

        schema.add_function(OntoFunction {
            id: "telecom.risk_alert".to_string(),
            name: "风险告警".to_string(),
            description: "Trigger alert when risk score is high".to_string(),
            input_attrs: vec!["risk_score".to_string()],
            conditions: vec![
                Condition {
                    attribute: "risk_score".to_string(),
                    operator: ConditionOperator::GT,
                    value: serde_json::json!(70.0),
                },
            ],
            body: FunctionBody {
                func_type: FunctionType::Builtin,
                code: None,
                llm_prompt: None,
            },
            targets: vec![],
            uses_llm: false,
        });

        schema
    }
}

fn create_telecom_graph() -> (Arc<AbutionGraphWrapper>, OntoSchema) {
    let schema = TelecomOntology::define();

    // Create schema registry and register
    let schema_registry = Arc::new(SchemaRegistry::new());
    schema_registry.register(schema.clone());

    // Create graph store
    let graph_store = Arc::new(GraphStore::new());

    // Create temporal engine
    let temporal_engine = Arc::new(TemporalEngine::new());

    // Create action engine
    let action_engine = Arc::new(ActionEngine::new());
    action_engine.register_from_schema(&schema);

    // Create other engines
    let causal_engine = Arc::new(CausalEngine::new());
    let auth_engine = Arc::new(AuthEngine::new());
    auth_engine.load_from_schema(&schema);
    let fusion_engine = Arc::new(GlobalFusionEngine::new());
    let olap_engine = Arc::new(OlapEngine::new());
    let ingest_layer = Arc::new(IngestLayer::new());

    let wrapper = AbutionGraphWrapper {
        schema_registry,
        graph_store,
        temporal_engine,
        action_engine,
        causal_engine,
        auth_engine,
        fusion_engine,
        olap_engine,
        ingest_layer,
    };

    (Arc::new(wrapper), schema)
}

struct AbutionGraphWrapper {
    schema_registry: Arc<SchemaRegistry>,
    graph_store: Arc<GraphStore>,
    temporal_engine: Arc<TemporalEngine>,
    action_engine: Arc<ActionEngine>,
    causal_engine: Arc<CausalEngine>,
    auth_engine: Arc<AuthEngine>,
    fusion_engine: Arc<GlobalFusionEngine>,
    olap_engine: Arc<OlapEngine>,
    ingest_layer: Arc<IngestLayer>,
}

// ============================================================================
// Demo Functions
// ============================================================================

fn demo_graph_operations(graph: &AbutionGraphWrapper) {
    info!("\n--- Graph Operations Demo ---");

    // Create sample customers
    let mut rng = rand::thread_rng();

    let customers: Vec<_> = (0..5).map(|i| {
        let mut attrs = HashMap::new();
        attrs.insert("name".to_string(), serde_json::json!(format!("Customer {}", i)));
        attrs.insert("phone_number".to_string(), serde_json::json!(format!("138{}", 10000000 + i)));
        attrs.insert("credit_score".to_string(), serde_json::json!(rng.gen_range(500..850)));
        attrs.insert("balance".to_string(), serde_json::json!(rng.gen_range(0.0..1000.0)));
        attrs.insert("risk_score".to_string(), serde_json::json!(rng.gen_range(0.0..100.0)));

        let entity = Entity::new("telecom.customer").with_attrs(attrs);
        let id = graph.graph_store.create_vertex(entity).unwrap();
        info!("Created customer: {}", id);
        id
    }).collect();

    // Create accounts for each customer
    let accounts: Vec<_> = customers.iter().map(|customer_id| {
        let mut attrs = HashMap::new();
        attrs.insert("account_number".to_string(), serde_json::json!(Uuid::new_v4().to_string()[..8].to_string()));
        attrs.insert("account_type".to_string(), serde_json::json!(if rng.gen_bool(0.7) { "postpaid" } else { "prepaid" }));
        attrs.insert("status".to_string(), serde_json::json!("active"));

        let entity = Entity::new("telecom.account").with_attrs(attrs);
        let id = graph.graph_store.create_vertex(entity).unwrap();

        // Create relationship: customer owns account
        let edge = Edge::new("telecom.owns_account", *customer_id, id);
        graph.graph_store.create_edge(edge).unwrap();

        info!("Created account: {} for customer: {}", id, customer_id);
        id
    }).collect();

    // Create devices
    let devices: Vec<_> = customers.iter().map(|customer_id| {
        let mut attrs = HashMap::new();
        attrs.insert("imei".to_string(), serde_json::json!(format!("{:015}", rng.gen::<u64>())));
        attrs.insert("device_type".to_string(), serde_json::json!(["smartphone", "tablet", "iot"][rng.gen_range(0..3)]));

        let entity = Entity::new("telecom.device").with_attrs(attrs);
        let id = graph.graph_store.create_vertex(entity).unwrap();

        // Create relationship: customer uses device
        let edge = Edge::new("telecom.uses_device", *customer_id, id);
        graph.graph_store.create_edge(edge).unwrap();

        id
    }).collect();

    // Create call records
    for (i, customer_id) in customers.iter().enumerate() {
        for day in 0..7 {
            for call_num in 0..rng.gen_range(2..10) {
                let mut attrs = HashMap::new();
                attrs.insert("caller_number".to_string(), serde_json::json!(format!("138{}", 10000000 + i)));
                attrs.insert("callee_number".to_string(), serde_json::json!(format!("139{}", rng.gen_range(10000000..99999999))));
                attrs.insert("duration_seconds".to_string(), serde_json::json!(rng.gen_range(30..600)));
                attrs.insert("call_type".to_string(), serde_json::json!(["voice", "video"][rng.gen_range(0..2)]));

                let entity = Entity::new("telecom.call_record").with_attrs(attrs);
                let record_id = graph.graph_store.create_vertex(entity).unwrap();

                // Create relationship
                let edge = Edge::new("telecom.makes_call", *customer_id, record_id);
                graph.graph_store.create_edge(edge).unwrap();

                // Add to temporal engine
                let timestamp = Utc::now() - Duration::days(day);
                graph.temporal_engine.add_data_point(
                    *customer_id,
                    "timestamp",
                    TimeGranularity::DAY,
                    timestamp,
                    "duration",
                    attrs.get("duration_seconds").unwrap().as_i64().unwrap() as f64,
                );
            }
        }
    }

    // Query graph stats
    let stats = graph.graph_store.stats();
    info!("Graph stats: {} vertices, {} edges", stats.vertex_count, stats.edge_count);

    // Traverse: find all call records for first customer
    let customer_id = &customers[0];
    let calls = graph.graph_store.traverse(
        *customer_id,
        2,  // max 2 hops
        Some(&["telecom.makes_call".to_string()]),
        TraverseDirection::Outgoing,
    );
    info!("Customer {} made {} calls (2-hop traversal)", customer_id, calls.paths.len());
}

fn demo_temporal_aggregation(graph: &AbutionGraphWrapper) {
    info!("\n--- Temporal Aggregation Demo ---");

    // Get all customers
    let customers = graph.graph_store.list_vertices_by_class("telecom.customer");
    let customer_ids: Vec<_> = customers.iter().map(|c| c.id).collect();

    // Simulate data usage for each customer over 30 days
    let mut rng = rand::thread_rng();
    for customer_id in &customer_ids {
        for day in 0..30 {
            let bytes = rng.gen_range(100_000..5_000_000);  // 100KB to 5MB
            let timestamp = Utc::now() - Duration::days(day as i64);

            graph.temporal_engine.add_data_point(
                *customer_id,
                "timestamp",
                TimeGranularity::DAY,
                timestamp,
                "data_usage",
                bytes as f64,
            );
        }
    }

    // Aggregate weekly data usage for first customer
    let first_customer = &customer_ids[0];
    let now = Utc::now();
    let week_ago = now - Duration::days(7);

    let result = graph.temporal_engine.aggregate(
        *first_customer,
        "timestamp",
        TimeGranularity::DAY,
        AggregationType::SUM,
        "data_usage",
        week_ago,
        now,
    );

    info!("Customer {} weekly data usage: {:.2} MB", first_customer, result.value / 1_000_000.0);
    info!("Sample count: {}", result.sample_count);

    // Get entity evolution
    let evolution = graph.temporal_engine.get_evolution(*first_customer);
    info!("Customer {} has {} temporal states recorded", first_customer, evolution.len());

    // Temporal stats
    let stats = graph.temporal_engine.stats();
    info!("Temporal engine stats: {} windows, {} entities", stats.window_count, stats.entity_count);
}

fn demo_action_functions(graph: &AbutionGraphWrapper) {
    info!("\n--- Action Functions Demo ---");

    // Create an order
    let customers = graph.graph_store.list_vertices_by_class("telecom.customer");
    if let Some(customer) = customers.first() {
        let mut order_attrs = HashMap::new();
        order_attrs.insert("order_type".to_string(), serde_json::json!("new_subscription"));
        order_attrs.insert("amount".to_string(), serde_json::json!(500.0));
        order_attrs.insert("status".to_string(), serde_json::json!("pending"));

        let order = Entity::new("telecom.order").with_attrs(order_attrs);
        let order_id = graph.graph_store.create_vertex(order).unwrap();

        // Create customer -> order relationship
        let edge = Edge::new("telecom.places_order", customer.id, order_id);
        graph.graph_store.create_edge(edge).unwrap();

        // Trigger action function
        let mut event = TriggerEvent::new(customer.id, "telecom.approve_order");
        event.changed_attributes.insert("credit_score".to_string(), serde_json::json!(700));
        event.changed_attributes.insert("amount".to_string(), serde_json::json!(500.0));

        graph.action_engine.trigger(event);

        // Process triggers
        let results = graph.action_engine.process_triggers();
        for result in &results {
            info!("Action '{}' executed: success={}, output={:?}",
                result.function_name, result.success, result.output);
        }

        // Check balance function (builtin)
        let check_event = TriggerEvent::new(customer.id, "telecom.check_balance");
        graph.action_engine.trigger(check_event);
        let balance_results = graph.action_engine.process_triggers();
        for result in &balance_results {
            info!("Balance check result: {:?}", result.output);
        }
    }

    // Action engine stats
    let stats = graph.action_engine.stats();
    info!("Action engine stats: {} functions registered, {} executions",
        stats.function_count, stats.execution_count);
}

fn demo_causal_tracking(graph: &AbutionGraphWrapper) {
    info!("\n--- Causal Tracking Demo ---");

    // Simulate a causal chain: late payment -> risk increase -> account suspension
    let customers = graph.graph_store.list_vertices_by_class("telecom.customer");
    if let Some(customer) = customers.first() {
        // Record risk increase event
        let risk_event = core::causal::CausalEvent {
            id: Uuid::new_v4(),
            entity_id: customer.id,
            event_type: "risk_increase".to_string(),
            timestamp: Utc::now(),
            causes: vec![],
            effects: vec![],
            attributes: {
                let mut attrs = HashMap::new();
                attrs.insert("risk_score".to_string(), serde_json::json!(85.0));
                attrs
            },
        };

        graph.causal_engine.record_event(risk_event);

        // Track causal chain
        let chain = graph.causal_engine.track_chain(customer.id);
        info!("Causal chain for customer {}: {} steps", customer.id, chain.steps.len());

        // Explain chain (simulated)
        let explanation = graph.causal_engine.explain_chain(&chain);
        info!("Causal explanation: {}", explanation.lines().take(5).collect::<Vec<_>>().join("\n"));
    }

    let stats = graph.causal_engine.stats();
    info!("Causal engine stats: {} events", stats.event_count);
}

fn demo_fusion_engine(graph: &AbutionGraphWrapper) {
    info!("\n--- Global Fusion Engine Demo ---");

    // Register a node
    let node_id = Uuid::new_v4();
    graph.fusion_engine.register_node(node_id, core::fusion::NodeCapacity {
        max_memory_mb: 32768,
        max_cpu_percent: 80.0,
        max_query_concurrency: 100,
    });

    // Index some entities with spatiotemporal data
    let customers = graph.graph_store.list_vertices_by_class("telecom.customer");
    for customer in customers.iter().take(3) {
        graph.fusion_engine.index_entity(
            customer.id,
            Utc::now(),
            Some((39.9, 116.4)),  // Beijing coordinates
            "telecom.customer",
        );
    }

    // Query by spatiotemporal range
    let now = Utc::now();
    let day_ago = now - Duration::days(1);
    let entities = graph.fusion_engine.query_spatiotemporal(
        (day_ago, now),
        Some((39.0, 115.0, 41.0, 118.0)),  // Beijing area
        Some(&["telecom.customer".to_string()]),
    );
    info!("Found {} customers in spatiotemporal query", entities.len());

    // Transaction demo
    let tx = graph.fusion_engine.begin_transaction();
    graph.fusion_engine.add_participant(
        &tx,
        core::fusion::StorageType::Graph,
        vec![
            core::fusion::Operation::Insert {
                table: "test".to_string(),
                data: serde_json::json!({"id": "test"}),
            },
        ],
    );

    if let Ok(prepared) = graph.fusion_engine.prepare(&tx) {
        info!("Transaction prepared: {}", prepared);
        if graph.fusion_engine.commit(&tx).is_ok() {
            info!("Transaction committed successfully");
        }
    }

    let stats = graph.fusion_engine.stats();
    info!("Fusion engine stats: {} indexed entities, {} committed tx",
        stats.indexed_entities, stats.committed_transactions);
}

fn demo_olap_engine(graph: &AbutionGraphWrapper) {
    info!("\n--- OLAP Engine Demo ---");

    // Create a data cube for customer analysis
    let cube = graph.olap_engine.create_cube(
        "customer_analysis",
        vec![
            core::olap::Dimension {
                name: "region".to_string(),
                hierarchy: vec!["country".to_string(), "region".to_string()],
                levels: vec![],
            },
            core::olap::Dimension {
                name: "plan_type".to_string(),
                hierarchy: vec!["plan_type".to_string()],
                levels: vec![],
            },
            core::olap::Dimension {
                name: "time".to_string(),
                hierarchy: vec!["year".to_string(), "month".to_string()],
                levels: vec![],
            },
        ],
        vec![
            core::olap::Measure {
                name: "revenue".to_string(),
                aggregation: AggregationType::SUM,
                source_field: "monthly_fee".to_string(),
            },
            core::olap::Measure {
                name: "customer_count".to_string(),
                aggregation: AggregationType::COUNT,
                source_field: "id".to_string(),
            },
        ],
    );
    info!("Created OLAP cube: {}", cube.name);

    // Populate cube with sample data
    let regions = vec!["beijing", "shanghai", "guangzhou"];
    let plan_types = vec!["prepaid", "postpaid"];

    let mut rng = rand::thread_rng();
    for region in &regions {
        for plan in &plan_types {
            for _ in 0..100 {
                let revenue = rng.gen_range(50.0..500.0) as f64;
                graph.olap_engine.aggregate_into_cube(
                    "customer_analysis",
                    vec![region.clone(), plan.clone(), "2024-01".to_string()],
                    {
                        let mut measures = HashMap::new();
                        measures.insert("revenue".to_string(), revenue);
                        measures.insert("customer_count".to_string(), 1.0);
                        measures
                    },
                ).unwrap();
            }
        }
    }

    // Roll up by region
    if let Ok(result) = graph.olap_engine.roll_up("customer_analysis", &["region".to_string()]) {
        info!("Roll-up by region:");
        for (key, values) in &result.data {
            info!("  Region {}: revenue={:.2}, customers={:.0}",
                key,
                values.get("revenue").unwrap_or(&0.0),
                values.get("customer_count").unwrap_or(&0.0));
        }
    }

    // Drill down
    if let Ok(result) = graph.olap_engine.drill_down("customer_analysis", &["region"]) {
        info!("Drill-down result: {} data points", result.data.len());
    }

    // Slice by prepaid
    if let Ok(result) = graph.olap_engine.slice("customer_analysis", "plan_type", "prepaid") {
        info!("Slice by prepaid: {} cells", result.data.len());
    }

    let stats = graph.olap_engine.stats();
    info!("OLAP engine stats: {} cubes, {} total cells", stats.cube_count, stats.total_cells);
}

fn demo_schema_compiler(schema: &OntoSchema) {
    info!("\n--- Schema Compiler Demo ---");

    let compiler = SchemaCompiler::new(schema.clone());
    let output = compiler.compile();

    info!("Generated DDL (first 500 chars):");
    info!("{}", &output.ddl_sql.chars().take(500).collect::<String>());

    info!("\nGenerated API endpoints:");
    for endpoint in output.api_spec.endpoints.iter().take(5) {
        info!("  {} {}", endpoint.method, endpoint.path);
    }
    info!("  ... and {} more endpoints", output.api_spec.endpoints.len() - 5);

    info!("\nGenerated TypeScript types (first 500 chars):");
    info!("{}", &output.typescript_types.chars().take(500).collect::<String>());

    info!("\nPermission checks: {}", output.permission_checks.len());
    info!("Causal rules: {}", output.causal_rules.len());
}
