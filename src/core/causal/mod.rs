//! Causal Tracking Engine
//!
//! Core capabilities:
//! - Automatic causal chain tracking
//! - Forward propagation (effects)
//! - Backward tracing (root causes)
//! - LLM-based causal explanation

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use crate::core::action::*;

pub struct CausalEngine {
    causal_graph: RwLock<CausalGraph>,
    event_log: RwLock<Vec<CausalEvent>>,
}

impl CausalEngine {
    pub fn new() -> Self {
        Self {
            causal_graph: RwLock::new(CausalGraph::new()),
            event_log: RwLock::new(Vec::new()),
        }
    }

    /// Record a causal event
    pub fn record_event(&self, event: CausalEvent) {
        let mut graph = self.causal_graph.write();
        graph.add_event(&event);

        let mut log = self.event_log.write();
        log.push(event);
    }

    /// Track causal chain from a source event
    pub fn track_chain(&self, source_id: Uuid) -> CausalChain {
        let graph = self.causal_graph.read();

        let mut chain = CausalChain {
            source,
            steps: Vec::new(),
        };

        // Forward propagation
        self.propagate_forward(&graph, source_id, 0, &mut chain);

        // Backward tracing
        chain.root_cause = self.find_root_cause(&graph, source_id);

        chain
    }

    fn propagate_forward(
        &self,
        graph: &CausalGraph,
        node_id: Uuid,
        depth: usize,
        chain: &mut CausalChain,
    ) {
        if depth > 10 {
            return;  // Prevent infinite loops
        }

        if let Some(effects) = graph.forward_edges.get(&node_id) {
            for effect_id in effects {
                chain.steps.push(CausalChainStep {
                    node_id: *effect_id,
                    relation: "caused".to_string(),
                    depth,
                });

                self.propagate_forward(graph, *effect_id, depth + 1, chain);
            }
        }
    }

    fn find_root_cause(&self, graph: &CausalGraph, node_id: Uuid) -> Option<Uuid> {
        // Find nodes with no incoming edges
        let root_nodes: HashSet<_> = graph.events.keys()
            .filter(|id| !graph.backward_edges.contains_key(id))
            .collect();

        // BFS to find shortest path to root
        let mut visited = HashSet::new();
        let mut queue = vec![node_id];

        while let Some(current) = queue.pop() {
            if root_nodes.contains(&current) {
                return Some(current);
            }

            if visited.contains(&current) {
                continue;
            }
            visited.insert(current);

            if let Some(causes) = graph.backward_edges.get(&current) {
                for cause in causes {
                    queue.push(*cause);
                }
            }
        }

        None
    }

    /// Explain causal chain using LLM
    pub async fn explain_chain(&self, chain: &CausalChain) -> String {
        // In production, this would call an LLM
        // For MVP, generate text explanation
        let mut explanation = String::new();
        explanation.push_str(&format!("Causal Chain from source {}\n", chain.source));
        explanation.push_str("=" .repeat(50));
        explanation.push('\n');

        for step in &chain.steps {
            explanation.push_str(&format!(
                "Step {}: Node {} ({})\n",
                step.depth, step.node_id, step.relation
            ));
        }

        if let Some(root) = chain.root_cause {
            explanation.push_str(&format!("\nRoot Cause: {}\n", root));
        }

        explanation
    }

    pub fn stats(&self) -> CausalStats {
        let graph = self.causal_graph.read();
        let log = self.event_log.read();

        CausalStats {
            event_count: graph.events.len(),
            chain_count: log.len(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CausalGraph {
    events: HashMap<Uuid, CausalEvent>,
    forward_edges: HashMap<Uuid, Vec<Uuid>>,
    backward_edges: HashMap<Uuid, Vec<Uuid>>,
}

impl CausalGraph {
    pub fn new() -> Self {
        Self {
            events: HashMap::new(),
            forward_edges: HashMap::new(),
            backward_edges: HashMap::new(),
        }
    }

    pub fn add_event(&mut self, event: &CausalEvent) {
        self.events.insert(event.id, event.clone());

        // Add edges
        for cause in &event.causes {
            self.forward_edges.entry(*cause).or_default().push(event.id);
            self.backward_edges.entry(event.id).or_default().push(*cause);
        }
    }
}

#[derive(Debug, Clone)]
pub struct CausalEvent {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub causes: Vec<Uuid>,
    pub effects: Vec<Uuid>,
    pub attributes: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct CausalChain {
    pub source: Uuid,
    pub root_cause: Option<Uuid>,
    pub steps: Vec<CausalChainStep>,
}

#[derive(Debug, Clone)]
pub struct CausalChainStep {
    pub node_id: Uuid,
    pub relation: String,
    pub depth: usize,
}

#[derive(Debug, Clone)]
pub struct CausalStats {
    pub event_count: usize,
    pub chain_count: usize,
}
