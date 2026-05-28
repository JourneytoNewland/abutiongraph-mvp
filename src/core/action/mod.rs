//! Action Function Engine
//!
//! Core capabilities:
//! - State-change triggered function execution
//! - LLM-based intelligent decision making
//! - Causal propagation chain
//! - Autonomous workflow execution

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use parking_lot::RwLock;
use anyhow::{Result, anyhow};
use crate::core::schema::*;

// ============================================================================
// Action Engine
// ============================================================================

/// Action Function Engine - Executes functions triggered by state changes
pub struct ActionEngine {
    function_registry: RwLock<HashMap<String, OntoFunction>>,
    trigger_queue: RwLock<VecDeque<TriggerEvent>>,
    execution_history: RwLock<Vec<ExecutionRecord>>,
}

impl ActionEngine {
    pub fn new() -> Self {
        Self {
            function_registry: RwLock::new(HashMap::new()),
            trigger_queue: RwLock::new(VecDeque::new()),
            execution_history: RwLock::new(Vec::new()),
        }
    }

    // =========================================================================
    // Function Registration
    // =========================================================================

    /// Register a function
    pub fn register_function(&self, function: OntoFunction) {
        let mut registry = self.function_registry.write();
        registry.insert(function.id.clone(), function);
    }

    /// Register multiple functions from schema
    pub fn register_from_schema(&self, schema: &OntoSchema) {
        let mut registry = self.function_registry.write();
        for (id, func) in &schema.functions {
            registry.insert(id.clone(), func.clone());
        }
    }

    /// Get a registered function
    pub fn get_function(&self, id: &str) -> Option<OntoFunction> {
        let registry = self.function_registry.read();
        registry.get(id).cloned()
    }

    // =========================================================================
    // Trigger and Execution
    // =========================================================================

    /// Trigger a function due to state change
    pub fn trigger(&self, event: TriggerEvent) {
        let mut queue = self.trigger_queue.write();
        queue.push_back(event);
    }

    /// Process all pending triggers
    pub fn process_triggers(&self) -> Vec<ExecutionResult> {
        let mut results = Vec::new();

        loop {
            let event = {
                let mut queue = self.trigger_queue.write();
                queue.pop_front()
            };

            let event = match event {
                Some(e) => e,
                None => break,
            };

            if let Some(function) = self.get_function(&event.function_id) {
                // Check conditions
                if self.evaluate_conditions(&function.conditions, &event) {
                    let result = self.execute_function(&function, &event);
                    results.push(result);
                }
            }
        }

        results
    }

    /// Execute a specific function
    pub fn execute_function(
        &self,
        function: &OntoFunction,
        event: &TriggerEvent,
    ) -> ExecutionResult {
        let start_time = Utc::now();

        // Extract inputs
        let inputs = self.extract_inputs(&function.input_attrs, event);

        // Execute based on function type
        let output = match function.body.func_type {
            FunctionType::Builtin => self.execute_builtin(&function.id, &inputs),
            FunctionType::Custom => {
                if let Some(code) = &function.body.code {
                    self.execute_custom(code, &inputs)
                } else {
                    Err(anyhow!("No code provided for custom function"))
                }
            }
            FunctionType::LLMDecision => {
                if let Some(prompt) = &function.body.llm_prompt {
                    self.execute_llm_decision(prompt, &inputs, event)
                } else {
                    Err(anyhow!("No LLM prompt provided"))
                }
            }
        };

        let result = ExecutionResult {
            function_id: function.id.clone(),
            function_name: function.name.clone(),
            event: event.clone(),
            inputs,
            output: output.clone(),
            success: output.is_ok(),
            error: output.as_ref().err().map(|e| e.to_string()),
            execution_time_ms: (Utc::now() - start_time).num_milliseconds() as u64,
        };

        // Record execution
        {
            let mut history = self.execution_history.write();
            history.push(ExecutionRecord {
                timestamp: start_time,
                result: result.clone(),
            });
        }

        result
    }

    fn evaluate_conditions(&self, conditions: &[Condition], event: &TriggerEvent) -> bool {
        for condition in conditions {
            let attr_value = event.changed_attributes.get(&condition.attribute);

            let matches = match condition.operator {
                ConditionOperator::EQ => {
                    attr_value.map(|v| v == &condition.value).unwrap_or(false)
                }
                ConditionOperator::NE => {
                    attr_value.map(|v| v != &condition.value).unwrap_or(true)
                }
                ConditionOperator::GT => {
                    if let (Some(serde_json::Value::Number(a)), serde_json::Value::Number(b)) =
                        (attr_value, &condition.value) {
                        a.as_f64().unwrap_or(0.0) > b.as_f64().unwrap_or(0.0)
                    } else {
                        false
                    }
                }
                ConditionOperator::GTE => {
                    if let (Some(serde_json::Value::Number(a)), serde_json::Value::Number(b)) =
                        (attr_value, &condition.value) {
                        a.as_f64().unwrap_or(0.0) >= b.as_f64().unwrap_or(0.0)
                    } else {
                        false
                    }
                }
                ConditionOperator::LT => {
                    if let (Some(serde_json::Value::Number(a)), serde_json::Value::Number(b)) =
                        (attr_value, &condition.value) {
                        a.as_f64().unwrap_or(0.0) < b.as_f64().unwrap_or(0.0)
                    } else {
                        false
                    }
                }
                ConditionOperator::LTE => {
                    if let (Some(serde_json::Value::Number(a)), serde_json::Value::Number(b)) =
                        (attr_value, &condition.value) {
                        a.as_f64().unwrap_or(0.0) <= b.as_f64().unwrap_or(0.0)
                    } else {
                        false
                    }
                }
                ConditionOperator::IN => {
                    if let Some(serde_json::Value::Array(arr)) = attr_value {
                        arr.contains(&condition.value)
                    } else {
                        false
                    }
                }
                ConditionOperator::NOT_IN => {
                    if let Some(serde_json::Value::Array(arr)) = attr_value {
                        !arr.contains(&condition.value)
                    } else {
                        true
                    }
                }
                ConditionOperator::LIKE => {
                    if let Some(serde_json::Value::String(s)) = attr_value {
                        if let serde_json::Value::String(pattern) = &condition.value {
                            s.contains(pattern.as_str())
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                }
                ConditionOperator::IS_NULL => attr_value.is_none(),
                ConditionOperator::IS_NOT_NULL => attr_value.is_some(),
            };

            if !matches {
                return false;
            }
        }

        true
    }

    fn extract_inputs(
        &self,
        input_attrs: &[String],
        event: &TriggerEvent,
    ) -> HashMap<String, serde_json::Value> {
        let mut inputs = HashMap::new();

        for attr in input_attrs {
            if let Some(value) = event.changed_attributes.get(attr) {
                inputs.insert(attr.clone(), value.clone());
            } else {
                // Try to get from entity attributes
                if let Some(value) = event.entity_state.get(attr) {
                    inputs.insert(attr.clone(), value.clone());
                }
            }
        }

        inputs
    }

    fn execute_builtin(
        &self,
        function_id: &str,
        inputs: &HashMap<String, serde_json::Value>,
    ) -> Result<serde_json::Value> {
        match function_id {
            "telecom.calculate_charges" => {
                let duration = inputs.get("duration")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let data_mb = inputs.get("data_mb")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);

                let charge = (duration as f64 * 0.01) + (data_mb * 0.001);
                Ok(serde_json::json!({ "total_charge": charge }))
            }
            "telecom.check_balance" => {
                let balance = inputs.get("balance")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let threshold = inputs.get("threshold")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(10.0);

                Ok(serde_json::json!({
                    "sufficient": balance >= threshold,
                    "balance": balance,
                    "threshold": threshold
                }))
            }
            "telecom.risk_score" => {
                let late_payments = inputs.get("late_payments")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let debt_ratio = inputs.get("debt_ratio")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);

                let score = (late_payments as f64 * 20.0) + (debt_ratio * 50.0);
                Ok(serde_json::json!({ "risk_score": score.min(100.0) }))
            }
            _ => Err(anyhow!("Unknown builtin function: {}", function_id)),
        }
    }

    fn execute_custom(
        &self,
        code: &str,
        inputs: &HashMap<String, serde_json::Value>,
    ) -> Result<serde_json::Value> {
        // In a real implementation, this would execute user code safely
        // For MVP, we just simulate execution
        Ok(serde_json::json!({
            "executed": true,
            "code": code,
            "inputs": inputs
        }))
    }

    fn execute_llm_decision(
        &self,
        prompt: &str,
        inputs: &HashMap<String, serde_json::Value>,
        event: &TriggerEvent,
    ) -> Result<serde_json::Value> {
        // In a real implementation, this would call an LLM
        // For MVP, we simulate LLM response based on inputs

        let mut simulated_response = serde_json::json!({
            "decision": "approved",
            "confidence": 0.85,
            "reasoning": format!("Based on inputs: {:?}", inputs),
        });

        // Simulate some logic based on the function name in prompt
        if prompt.contains("fraud") || prompt.contains("风险") {
            let risk_score = inputs.get("risk_score")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);

            simulated_response = serde_json::json!({
                "decision": if risk_score > 70.0 { "rejected" } else { "approved" },
                "confidence": 0.90,
                "risk_level": if risk_score > 70.0 { "high" } else { "low" },
                "risk_score": risk_score,
            });
        } else if prompt.contains("credit") || prompt.contains("信用") {
            let credit_score = inputs.get("credit_score")
                .and_then(|v| v.as_i64())
                .unwrap_or(700);

            simulated_response = serde_json::json!({
                "decision": if credit_score >= 650 { "approved" } else { "denied" },
                "credit_limit": if credit_score >= 750 { 10000 } else if credit_score >= 650 { 5000 } else { 1000 },
                "credit_score": credit_score,
            });
        }

        Ok(simulated_response)
    }

    // =========================================================================
    // Causal Propagation
    // =========================================================================

    /// Propagate effects to target entities
    pub fn propagate(
        &self,
        source_event: &TriggerEvent,
        targets: &[String],
        results: &[ExecutionResult],
    ) -> Vec<PropagationStep> {
        let mut steps = Vec::new();

        for target_id in targets {
            for result in results {
                if result.success {
                    steps.push(PropagationStep {
                        source_event: source_event.clone(),
                        target_id: target_id.clone(),
                        effect: result.output.clone(),
                        triggered_function: result.function_id.clone(),
                    });
                }
            }
        }

        steps
    }

    /// Build causal chain from a source event
    pub fn build_causal_chain(
        &self,
        source_event: &TriggerEvent,
        max_depth: usize,
    ) -> CausalChain {
        let mut chain = CausalChain {
            source: source_event.entity_id,
            steps: Vec::new(),
        };

        self.build_chain_recursive(source_event, max_depth, 0, &mut chain);

        chain
    }

    fn build_chain_recursive(
        &self,
        event: &TriggerEvent,
        max_depth: usize,
        current_depth: usize,
        chain: &mut CausalChain,
    ) {
        if current_depth >= max_depth {
            return;
        }

        // Find triggered functions
        let registry = self.function_registry.read();
        let triggered: Vec<_> = registry.values()
            .filter(|f| {
                f.conditions.iter().any(|c| {
                    event.changed_attributes.contains_key(&c.attribute)
                })
            })
            .collect();

        drop(registry);

        for function in triggered {
            chain.steps.push(CausalStep {
                depth: current_depth,
                function_id: function.id.clone(),
                function_name: function.name.clone(),
                targets: function.targets.clone(),
                effect_summary: format!("{:?}", function.body.func_type),
            });

            // Recursive propagation
            let next_event = TriggerEvent {
                entity_id: Uuid::new_v4(),  // Next entity in chain
                function_id: function.id.clone(),
                old_state: event.new_state.clone(),
                new_state: event.new_state.clone(),
                changed_attributes: HashMap::new(),
                triggered_at: Utc::now(),
            };

            self.build_chain_recursive(&next_event, max_depth, current_depth + 1, chain);
        }
    }

    // =========================================================================
    // Stats
    // =========================================================================

    pub fn stats(&self) -> ActionStats {
        let registry = self.function_registry.read();
        let history = self.execution_history.read();
        let queue = self.trigger_queue.read();

        ActionStats {
            function_count: registry.len(),
            execution_count: history.len(),
            pending_triggers: queue.len(),
        }
    }
}

// ============================================================================
// Supporting Types
// ============================================================================

#[derive(Debug, Clone)]
pub struct TriggerEvent {
    pub entity_id: Uuid,
    pub function_id: String,
    pub old_state: HashMap<String, serde_json::Value>,
    pub new_state: HashMap<String, serde_json::Value>,
    pub changed_attributes: HashMap<String, serde_json::Value>,
    pub triggered_at: DateTime<Utc>,
}

impl TriggerEvent {
    pub fn new(entity_id: Uuid, function_id: &str) -> Self {
        Self {
            entity_id,
            function_id: function_id.to_string(),
            old_state: HashMap::new(),
            new_state: HashMap::new(),
            changed_attributes: HashMap::new(),
            triggered_at: Utc::now(),
        }
    }

    pub fn with_change(mut self, key: &str, old: serde_json::Value, new: serde_json::Value) -> Self {
        self.old_state.insert(key.to_string(), old);
        self.new_state.insert(key.to_string(), new.clone());
        self.changed_attributes.insert(key.to_string(), new);
        self
    }

    pub fn with_state(mut self, state: HashMap<String, serde_json::Value>) -> Self {
        self.new_state = state.clone();
        self.changed_attributes = state;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub function_id: String,
    pub function_name: String,
    pub event: TriggerEvent,
    pub inputs: HashMap<String, serde_json::Value>,
    pub output: Result<serde_json::Value>,
    pub success: bool,
    pub error: Option<String>,
    pub execution_time_ms: u64,
}

#[derive(Debug, Clone)]
pub struct ExecutionRecord {
    pub timestamp: DateTime<Utc>,
    pub result: ExecutionResult,
}

#[derive(Debug, Clone)]
pub struct PropagationStep {
    pub source_event: TriggerEvent,
    pub target_id: String,
    pub effect: serde_json::Value,
    pub triggered_function: String,
}

#[derive(Debug, Clone)]
pub struct CausalChain {
    pub source: Uuid,
    pub steps: Vec<CausalStep>,
}

#[derive(Debug, Clone)]
pub struct CausalStep {
    pub depth: usize,
    pub function_id: String,
    pub function_name: String,
    pub targets: Vec<String>,
    pub effect_summary: String,
}

#[derive(Debug, Clone)]
pub struct ActionStats {
    pub function_count: usize,
    pub execution_count: usize,
    pub pending_triggers: usize,
}
