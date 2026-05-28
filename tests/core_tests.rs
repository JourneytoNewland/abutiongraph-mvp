//! Core Module Tests

use abutiongraph_mvp::core::*;
use uuid::Uuid;
use std::collections::HashMap;

#[test]
fn test_schema_definition() {
    let schema = TelecomOntology::define();

    assert!(schema.classes.contains_key("telecom.customer"));
    assert!(schema.classes.contains_key("telecom.account"));
    assert!(schema.classes.contains_key("telecom.device"));
    assert!(schema.classes.contains_key("telecom.order"));

    assert!(schema.relations.contains_key("telecom.owns_account"));
    assert!(schema.relations.contains_key("telecom.makes_call"));

    assert!(schema.functions.contains_key("telecom.check_balance"));
    assert!(schema.functions.contains_key("telecom.approve_order"));
}

#[test]
fn test_schema_compiler() {
    let schema = TelecomOntology::define();
    let compiler = SchemaCompiler::new(schema.clone());
    let output = compiler.compile();

    // DDL should contain CREATE TABLE statements
    assert!(output.ddl_sql.contains("CREATE TABLE"));

    // API spec should have endpoints
    assert!(!output.api_spec.endpoints.is_empty());

    // TypeScript types should be generated
    assert!(output.typescript_types.contains("export interface"));
}

#[test]
fn test_graph_operations() {
    let store = GraphStore::new();

    // Create a customer
    let mut attrs = HashMap::new();
    attrs.insert("name".to_string(), serde_json::json!("Test Customer"));
    attrs.insert("phone".to_string(), serde_json::json!("13800138000"));

    let customer = Entity::new("telecom.customer").with_attrs(attrs);
    let customer_id = store.create_vertex(customer).unwrap();

    // Verify creation
    let retrieved = store.get_vertex(customer_id).unwrap();
    assert_eq!(retrieved.class_id, "telecom.customer");
    assert_eq!(retrieved.get_attr("name").unwrap().as_str().unwrap(), "Test Customer");

    // Create an account
    let account = Entity::new("telecom.account");
    let account_id = store.create_vertex(account).unwrap();

    // Create relationship
    let edge = Edge::new("telecom.owns_account", customer_id, account_id);
    store.create_edge(edge).unwrap();

    // Query relationships
    let neighbors = store.get_neighbors(
        customer_id,
        None,
        graph::TraverseDirection::Outgoing,
    );

    assert_eq!(neighbors.len(), 1);
    assert_eq!(neighbors[0].neighbor_id, account_id);
}

#[test]
fn test_temporal_aggregation() {
    let engine = TemporalEngine::new();
    let entity_id = Uuid::new_v4();
    let now = chrono::Utc::now();

    // Add data points over 7 days
    for day in 0..7 {
        let timestamp = now - chrono::Duration::days(day);
        engine.add_data_point(
            entity_id,
            "timestamp",
            schema::TimeGranularity::DAY,
            timestamp,
            "data_usage",
            (day + 1) as f64 * 1000.0,
        );
    }

    // Aggregate weekly
    let week_ago = now - chrono::Duration::days(7);
    let result = engine.aggregate(
        entity_id,
        "timestamp",
        schema::TimeGranularity::DAY,
        schema::AggregationType::SUM,
        "data_usage",
        week_ago,
        now,
    );

    // SUM should be 1+2+3+4+5+6+7 = 28 * 1000 = 28000
    assert!((result.value - 28000.0).abs() < 0.01);

    // Stats
    let stats = engine.stats();
    assert!(stats.window_count > 0);
}

#[test]
fn test_action_function_trigger() {
    let engine = ActionEngine::new();

    // Register a function
    let function = schema::OntoFunction {
        id: "test.func".to_string(),
        name: "Test Function".to_string(),
        description: "Test".to_string(),
        input_attrs: vec!["value".to_string()],
        conditions: vec![
            schema::Condition {
                attribute: "value".to_string(),
                operator: schema::ConditionOperator::GT,
                value: serde_json::json!(10),
            }
        ],
        body: schema::FunctionBody {
            func_type: schema::FunctionType::Builtin,
            code: None,
            llm_prompt: None,
        },
        targets: vec![],
        uses_llm: false,
    };

    engine.register_function(function);

    // Trigger with condition met
    let mut event = action::TriggerEvent::new(Uuid::new_v4(), "test.func");
    event.changed_attributes.insert("value".to_string(), serde_json::json!(20));

    engine.trigger(event);
    let results = engine.process_triggers();

    assert_eq!(results.len(), 1);
    assert!(results[0].success);
}

#[test]
fn test_builtin_function_charges() {
    let engine = ActionEngine::new();
    let function = schema::OntoFunction {
        id: "telecom.calculate_charges".to_string(),
        name: "Calculate Charges".to_string(),
        description: "Calculate charges".to_string(),
        input_attrs: vec!["duration".to_string(), "data_mb".to_string()],
        conditions: vec![],
        body: schema::FunctionBody {
            func_type: schema::FunctionType::Builtin,
            code: None,
            llm_prompt: None,
        },
        targets: vec![],
        uses_llm: false,
    };

    engine.register_function(function);

    let mut event = action::TriggerEvent::new(Uuid::new_v4(), "telecom.calculate_charges");
    event.changed_attributes.insert("duration".to_string(), serde_json::json!(300)); // 300 seconds
    event.changed_attributes.insert("data_mb".to_string(), serde_json::json!(1000.0)); // 1000 MB

    engine.trigger(event);
    let results = engine.process_triggers();

    assert!(results[0].success);
    let output = results[0].output.as_ref().unwrap();
    // 300 * 0.01 + 1000 * 0.001 = 3.0 + 1.0 = 4.0
    let total_charge = output.get("total_charge").unwrap().as_f64().unwrap();
    assert!((total_charge - 4.0).abs() < 0.01);
}
