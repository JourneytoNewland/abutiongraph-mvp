//! Graph Storage Engine
//!
//! Core components:
//! - GraphStore: Distributed graph storage with vertices and edges
//! - Entity: Graph vertex with properties
//! - Edge: Graph edge with properties
//! - GraphQuery: Query engine supporting traversal

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use parking_lot::RwLock;
use anyhow::{Result, anyhow};
use smallvec::SmallVec;
use crate::core::schema::*;

// ============================================================================
// Graph Store - Core storage engine
// ============================================================================

/// Graph Store - In-memory distributed graph storage
pub struct GraphStore {
    vertices: RwLock<HashMap<Uuid, Entity>>,
    edges: RwLock<HashMap<Uuid, Edge>>,
    vertex_index: RwLock<HashMap<String, HashSet<Uuid>>>,  // class -> vertex IDs
    edge_index: RwLock<HashMap<String, HashSet<Uuid>>>,     // relation -> edge IDs
    adjacency: RwLock<HashMap<Uuid, AdjacencyList>>,
}

struct AdjacencyList {
    outgoing: HashMap<String, Vec<EdgeRef>>,  // relation -> edges
    incoming: HashMap<String, Vec<EdgeRef>>,  // relation -> edges
}

#[derive(Clone, Debug)]
struct EdgeRef {
    edge_id: Uuid,
    target_id: Uuid,
}

impl GraphStore {
    pub fn new() -> Self {
        Self {
            vertices: RwLock::new(HashMap::new()),
            edges: RwLock::new(HashMap::new()),
            vertex_index: RwLock::new(HashMap::new()),
            edge_index: RwLock::new(HashMap::new()),
            adjacency: RwLock::new(HashMap::new()),
        }
    }

    // =========================================================================
    // Vertex Operations
    // =========================================================================

    /// Create a new vertex
    pub fn create_vertex(&self, entity: Entity) -> Result<Uuid> {
        let id = entity.id;
        let class_id = entity.class_id.clone();

        // Validate schema
        // TODO: Check against registered schema

        // Insert vertex
        {
            let mut vertices = self.vertices.write();
            vertices.insert(id, entity);
        }

        // Update index
        {
            let mut index = self.vertex_index.write();
            index.entry(class_id.clone()).or_default().insert(id);
        }

        // Initialize adjacency
        {
            let mut adj = self.adjacency.write();
            adj.insert(id, AdjacencyList {
                outgoing: HashMap::new(),
                incoming: HashMap::new(),
            });
        }

        Ok(id)
    }

    /// Get vertex by ID
    pub fn get_vertex(&self, id: Uuid) -> Option<Entity> {
        let vertices = self.vertices.read();
        vertices.get(&id).cloned()
    }

    /// Update vertex
    pub fn update_vertex(&self, id: Uuid, updates: HashMap<String, serde_json::Value>) -> Result<Entity> {
        let mut vertices = self.vertices.write();

        let entity = vertices.get_mut(&id)
            .ok_or_else(|| anyhow!("Vertex {} not found", id))?;

        for (key, value) in updates {
            entity.attributes.insert(key, value);
        }
        entity.updated_at = Utc::now();

        Ok(entity.clone())
    }

    /// Delete vertex and its edges
    pub fn delete_vertex(&self, id: Uuid) -> Result<()> {
        // Remove from index
        {
            let vertices = self.vertices.read();
            if let Some(entity) = vertices.get(&id) {
                let mut index = self.vertex_index.write();
                if let Some(ids) = index.get_mut(&entity.class_id) {
                    ids.remove(&id);
                }
            }
        }

        // Remove edges
        self.remove_edges_for_vertex(id);

        // Remove from adjacency
        {
            let mut adj = self.adjacency.write();
            adj.remove(&id);
        }

        // Remove vertex
        {
            let mut vertices = self.vertices.write();
            vertices.remove(&id);
        }

        Ok(())
    }

    /// List vertices by class
    pub fn list_vertices_by_class(&self, class_id: &str) -> Vec<Entity> {
        let index = self.vertex_index.read();
        let vertices = self.vertices.read();

        index.get(class_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| vertices.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn remove_edges_for_vertex(&self, vertex_id: Uuid) {
        let adj = self.adjacency.read();
        if let Some(adj_list) = adj.get(&vertex_id) {
            // Collect all edge IDs to remove
            let mut edges_to_remove = Vec::new();

            for edges in adj_list.outgoing.values() {
                for edge_ref in edges {
                    edges_to_remove.push(edge_ref.edge_id);
                }
            }

            for edges in adj_list.incoming.values() {
                for edge_ref in edges {
                    edges_to_remove.push(edge_ref.edge_id);
                }
            }

            drop(adj);

            // Remove edges
            let mut edges = self.edges.write();
            let mut edge_index = self.edge_index.write();

            for edge_id in edges_to_remove {
                if let Some(edge) = edges.remove(&edge_id) {
                    if let Some(ids) = edge_index.get_mut(&edge.relation_id) {
                        ids.remove(&edge_id);
                    }
                }
            }
        }
    }

    // =========================================================================
    // Edge Operations
    // =========================================================================

    /// Create a new edge
    pub fn create_edge(&self, edge: Edge) -> Result<Uuid> {
        let id = edge.id;
        let relation_id = edge.relation_id.clone();
        let source_id = edge.source_id;
        let target_id = edge.target_id;

        // Validate source and target exist
        {
            let vertices = self.vertices.read();
            if !vertices.contains_key(&source_id) {
                return Err(anyhow!("Source vertex {} not found", source_id));
            }
            if !vertices.contains_key(&target_id) {
                return Err(anyhow!("Target vertex {} not found", target_id));
            }
        }

        // Insert edge
        {
            let mut edges = self.edges.write();
            edges.insert(id, edge.clone());
        }

        // Update edge index
        {
            let mut edge_index = self.edge_index.write();
            edge_index.entry(relation_id.clone()).or_default().insert(id);
        }

        // Update adjacency
        {
            let mut adj = self.adjacency.write();

            // Outgoing from source
            adj.entry(source_id)
                .or_insert_with(|| AdjacencyList {
                    outgoing: HashMap::new(),
                    incoming: HashMap::new(),
                })
                .outgoing
                .entry(relation_id.clone())
                .or_default()
                .push(EdgeRef { edge_id: id, target_id });

            // Incoming to target
            adj.entry(target_id)
                .or_insert_with(|| AdjacencyList {
                    outgoing: HashMap::new(),
                    incoming: HashMap::new(),
                })
                .incoming
                .entry(relation_id.clone())
                .or_default()
                .push(EdgeRef { edge_id: id, target_id: source_id });
        }

        Ok(id)
    }

    /// Get edge by ID
    pub fn get_edge(&self, id: Uuid) -> Option<Edge> {
        let edges = self.edges.read();
        edges.get(&id).cloned()
    }

    /// Delete edge
    pub fn delete_edge(&self, id: Uuid) -> Result<()> {
        let edge = {
            let mut edges = self.edges.write();
            edges.remove(&id)
        };

        if let Some(edge) = edge {
            // Remove from edge index
            {
                let mut edge_index = self.edge_index.write();
                if let Some(ids) = edge_index.get_mut(&edge.relation_id) {
                    ids.remove(&id);
                }
            }

            // Remove from adjacency
            {
                let mut adj = self.adjacency.write();
                if let Some(adj_list) = adj.get_mut(&edge.source_id) {
                    if let Some(outgoing) = adj_list.outgoing.get_mut(&edge.relation_id) {
                        outgoing.retain(|e| e.edge_id != id);
                    }
                }
                if let Some(adj_list) = adj.get_mut(&edge.target_id) {
                    if let Some(incoming) = adj_list.incoming.get_mut(&edge.relation_id) {
                        incoming.retain(|e| e.edge_id != id);
                    }
                }
            }

            Ok(())
        } else {
            Err(anyhow!("Edge {} not found", id))
        }
    }

    // =========================================================================
    // Traversal Operations
    // =========================================================================

    /// Traverse from source vertex
    pub fn traverse(
        &self,
        source_id: Uuid,
        max_hops: usize,
        relation_types: Option<&[String]>,
        direction: TraverseDirection,
    ) -> TraversalResult {
        let mut result = TraversalResult {
            paths: Vec::new(),
            visited: HashSet::new(),
        };

        let relations: Option<HashSet<String>> = relation_types.map(|r| r.iter().cloned().collect());

        self.traverse_bfs(
            source_id,
            max_hops,
            relations.as_ref(),
            direction,
            Vec::new(),
            &mut result,
        );

        result
    }

    fn traverse_bfs(
        &self,
        current_id: Uuid,
        remaining_hops: usize,
        relations: Option<&HashSet<String>>,
        direction: TraverseDirection,
        mut current_path: Vec<PathStep>,
        result: &mut TraversalResult,
    ) {
        if remaining_hops == 0 || result.visited.contains(&current_id) {
            return;
        }

        result.visited.insert(current_id);

        let adj = self.adjacency.read();
        let adj_list = match adj.get(&current_id) {
            Some(a) => a,
            None => return,
        };

        let edges_to_traverse: Vec<_> = match direction {
            TraverseDirection::Outgoing => {
                let outgoing = &adj_list.outgoing;
                match relations {
                    Some(rels) => outgoing.iter()
                        .filter(|(rel, _)| rels.contains(*rel))
                        .flat_map(|(_, edges)| edges.iter())
                        .collect(),
                    None => outgoing.values().flatten().collect(),
                }
            }
            TraverseDirection::Incoming => {
                let incoming = &adj_list.incoming;
                match relations {
                    Some(rels) => incoming.iter()
                        .filter(|(rel, _)| rels.contains(*rel))
                        .flat_map(|(_, edges)| edges.iter())
                        .collect(),
                    None => incoming.values().flatten().collect(),
                }
            }
            TraverseDirection::Both => {
                let mut edges = Vec::new();
                if let Some(outgoing) = relations.as_ref() {
                    for (rel, e) in &adj_list.outgoing {
                        if outgoing.contains(rel) {
                            edges.extend(e.iter().cloned());
                        }
                    }
                } else {
                    for e in adj_list.outgoing.values() {
                        edges.extend(e.iter().cloned());
                    }
                }
                if let Some(incoming) = relations.as_ref() {
                    for (rel, e) in &adj_list.incoming {
                        if incoming.contains(rel) {
                            edges.extend(e.iter().cloned());
                        }
                    }
                } else {
                    for e in adj_list.incoming.values() {
                        edges.extend(e.iter().cloned());
                    }
                }
                edges
            }
        };

        for edge_ref in edges_to_traverse {
            let next_id = edge_ref.target_id;

            let mut new_path = current_path.clone();
            new_path.push(PathStep {
                vertex_id: current_id,
                edge_id: Some(edge_ref.edge_id),
                relation: edge_ref.edge_id.to_string(), // TODO: Get actual relation name
            });

            if !result.visited.contains(&next_id) {
                result.paths.push(new_path.clone());
            }

            self.traverse_bfs(
                next_id,
                remaining_hops - 1,
                relations,
                direction,
                new_path,
                result,
            );
        }
    }

    /// Get neighbors of a vertex
    pub fn get_neighbors(
        &self,
        vertex_id: Uuid,
        relation_types: Option<&[String]>,
        direction: TraverseDirection,
    ) -> Vec<NeighborEntry> {
        let adj = self.adjacency.read();
        let adj_list = match adj.get(&vertex_id) {
            Some(a) => a,
            None => return Vec::new(),
        };

        let relations: Option<HashSet<String>> = relation_types.map(|r| r.iter().cloned().collect());
        let mut neighbors = Vec::new();

        match direction {
            TraverseDirection::Outgoing => {
                for (rel, edges) in &adj_list.outgoing {
                    if let Some(rels) = &relations {
                        if !rels.contains(*rel) {
                            continue;
                        }
                    }
                    for edge in edges {
                        neighbors.push(NeighborEntry {
                            neighbor_id: edge.target_id,
                            relation: rel.clone(),
                            direction: Direction::Outgoing,
                        });
                    }
                }
            }
            TraverseDirection::Incoming => {
                for (rel, edges) in &adj_list.incoming {
                    if let Some(rels) = &relations {
                        if !rels.contains(*rel) {
                            continue;
                        }
                    }
                    for edge in edges {
                        neighbors.push(NeighborEntry {
                            neighbor_id: edge.target_id,
                            relation: rel.clone(),
                            direction: Direction::Incoming,
                        });
                    }
                }
            }
            TraverseDirection::Both => {
                // Outgoing
                for (rel, edges) in &adj_list.outgoing {
                    if let Some(rels) = &relations {
                        if !rels.contains(*rel) {
                            continue;
                        }
                    }
                    for edge in edges {
                        neighbors.push(NeighborEntry {
                            neighbor_id: edge.target_id,
                            relation: rel.clone(),
                            direction: Direction::Outgoing,
                        });
                    }
                }
                // Incoming
                for (rel, edges) in &adj_list.incoming {
                    if let Some(rels) = &relations {
                        if !rels.contains(*rel) {
                            continue;
                        }
                    }
                    for edge in edges {
                        neighbors.push(NeighborEntry {
                            neighbor_id: edge.target_id,
                            relation: rel.clone(),
                            direction: Direction::Incoming,
                        });
                    }
                }
            }
        }

        neighbors
    }

    // =========================================================================
    // Stats
    // =========================================================================

    pub fn stats(&self) -> GraphStats {
        let vertices = self.vertices.read();
        let edges = self.edges.read();

        GraphStats {
            vertex_count: vertices.len(),
            edge_count: edges.len(),
            class_distribution: {
                let index = self.vertex_index.read();
                index.iter()
                    .map(|(k, v)| (k.clone(), v.len()))
                    .collect()
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub class_id: String,  // e.g., "telecom.customer"
    pub attributes: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity {
    pub fn new(class_id: &str) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            class_id: class_id.to_string(),
            attributes: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn with_attrs(mut self, attrs: HashMap<String, serde_json::Value>) -> Self {
        self.attributes = attrs;
        self
    }

    pub fn get_attr(&self, key: &str) -> Option<&serde_json::Value> {
        self.attributes.get(key)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub id: Uuid,
    pub relation_id: String,  // e.g., "telecom.owns_device"
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub properties: HashMap<String, serde_json::Value>,
    pub weight: Option<f64>,
    pub created_at: DateTime<Utc>,
}

impl Edge {
    pub fn new(relation_id: &str, source_id: Uuid, target_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            relation_id: relation_id.to_string(),
            source_id,
            target_id,
            properties: HashMap::new(),
            weight: None,
            created_at: Utc::now(),
        }
    }

    pub fn with_props(mut self, props: HashMap<String, serde_json::Value>) -> Self {
        self.properties = props;
        self
    }

    pub fn with_weight(mut self, weight: f64) -> Self {
        self.weight = Some(weight);
        self
    }
}

#[derive(Debug, Clone)]
pub struct TraversalResult {
    pub paths: Vec<Vec<PathStep>>,
    pub visited: HashSet<Uuid>,
}

#[derive(Debug, Clone)]
pub struct PathStep {
    pub vertex_id: Uuid,
    pub edge_id: Option<Uuid>,
    pub relation: String,
}

#[derive(Debug, Clone)]
pub struct NeighborEntry {
    pub neighbor_id: Uuid,
    pub relation: String,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Outgoing,
    Incoming,
}

#[derive(Debug, Clone, Copy)]
pub enum TraverseDirection {
    Outgoing,
    Incoming,
    Both,
}

#[derive(Debug, Clone)]
pub struct GraphStats {
    pub vertex_count: usize,
    pub edge_count: usize,
    pub class_distribution: HashMap<String, usize>,
}
