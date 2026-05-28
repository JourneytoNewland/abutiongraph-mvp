//! AbutionGraph MVP - Native Ontology Database
//!
//! A minimal viable product demonstrating:
//! - Ontology Schema (Concepts, Relations, Functions, Axioms, Instances)
//! - Graph Storage Engine
//! - Temporal Aggregation Engine
//! - Action Function Engine
//! - Causal Tracking Engine
//! - Global Fusion Engine

pub mod schema;
pub mod graph;
pub mod temporal;
pub mod action;
pub mod causal;
pub mod auth;
pub mod fusion;
pub mod olap;
pub mod ingest;

use std::sync::Arc;
use dashmap::DashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

pub use schema::*;
pub use graph::*;
pub use temporal::*;
pub use action::*;
pub use causal::*;
pub use auth::*;
pub use fusion::*;
pub use olap::*;
pub use ingest::*;

/// Global instance of AbutionGraph
pub struct AbutionGraph {
    pub schema_registry: Arc<SchemaRegistry>,
    pub graph_store: Arc<GraphStore>,
    pub temporal_engine: Arc<TemporalEngine>,
    pub action_engine: Arc<ActionEngine>,
    pub causal_engine: Arc<CausalEngine>,
    pub auth_engine: Arc<AuthEngine>,
    pub fusion_engine: Arc<GlobalFusionEngine>,
}

impl AbutionGraph {
    pub fn new() -> Self {
        Self {
            schema_registry: Arc::new(SchemaRegistry::new()),
            graph_store: Arc::new(GraphStore::new()),
            temporal_engine: Arc::new(TemporalEngine::new()),
            action_engine: Arc::new(ActionEngine::new()),
            causal_engine: Arc::new(CausalEngine::new()),
            auth_engine: Arc::new(AuthEngine::new()),
            fusion_engine: Arc::new(GlobalFusionEngine::new()),
        }
    }

    pub fn with_telecom_schema(self) -> Self {
        // Register telecom ontology schema
        let telecom_schema = TelecomOntology::define();
        self.schema_registry.register(telecom_schema);
        self
    }
}
