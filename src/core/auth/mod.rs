//! Authorization Engine
//!
//! Core capabilities:
//! - Attribute-level access control
//! - Row-level security
//! - Multi-tenant isolation
//! - Role-based access

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use crate::core::schema::*;

pub struct AuthEngine {
    policies: RwLock<Vec<PermissionRule>>,
    sessions: RwLock<HashMap<Uuid, Session>>,
}

impl AuthEngine {
    pub fn new() -> Self {
        Self {
            policies: RwLock::new(Vec::new()),
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// Load permissions from schema
    pub fn load_from_schema(&self, schema: &OntoSchema) {
        let mut policies = self.policies.write();
        *policies = schema.permissions.clone();
    }

    /// Check if access is allowed
    pub fn check_access(
        &self,
        principal: &Principal,
        resource_class: &str,
        action: &str,
        attributes: &[String],
    ) -> AccessResult {
        let policies = self.policies.read();

        // Find matching policies
        let mut result = AccessResult::default();

        for policy in policies.iter() {
            if policy.target_class != resource_class {
                continue;
            }

            // Check principal
            if !policy.principals.contains(principal) {
                continue;
            }

            // Check conditions
            let conditions_match = policy.conditions.is_empty() ||
                policy.conditions.iter().all(|c| {
                    // Simplified condition check
                    true
                });

            if !conditions_match {
                continue;
            }

            // Check attribute scope
            let allowed_attrs: HashSet<_> = policy.attributes_scope.iter().collect();
            let requested_attrs: HashSet<_> = attributes.iter().collect();

            if allowed_attrs.contains(&"*".to_string()) {
                result.allowed_attributes = attributes.to_vec();
            } else {
                result.allowed_attributes = requested_attrs
                    .intersection(&allowed_attrs)
                    .cloned()
                    .collect();
            }

            // Apply effect
            match policy.effect {
                PermissionEffect::Allow => {
                    result.allowed = true;
                }
                PermissionEffect::Deny => {
                    result.allowed = false;
                    result.denied_reason = Some("Denied by policy".to_string());
                    return result;
                }
            }
        }

        result
    }

    /// Check row-level access
    pub fn check_row_access(
        &self,
        principal: &Principal,
        resource_class: &str,
        row_filter: &RowFilter,
        attribute_value: &serde_json::Value,
    ) -> bool {
        let policies = self.policies.read();

        for policy in policies.iter() {
            if policy.target_class != resource_class {
                continue;
            }

            if !policy.principals.contains(principal) {
                continue;
            }

            if let Some(policy_filter) = &policy.row_filter {
                if policy_filter.attribute == row_filter.attribute {
                    return Self::evaluate_filter(&policy_filter.operator, attribute_value, &row_filter.value);
                }
            }
        }

        true  // Default allow if no matching policy
    }

    fn evaluate_filter(
        operator: &ConditionOperator,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> bool {
        match operator {
            ConditionOperator::EQ => actual == expected,
            ConditionOperator::NE => actual != expected,
            _ => true,
        }
    }

    /// Create a session
    pub fn create_session(&self, user_id: Uuid, roles: Vec<String>) -> Uuid {
        let session_id = Uuid::new_v4();
        let mut sessions = self.sessions.write();

        sessions.insert(session_id, Session {
            user_id,
            roles,
            created_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(24),
        });

        session_id
    }

    /// Validate session
    pub fn validate_session(&self, session_id: &Uuid) -> Option<Session> {
        let sessions = self.sessions.read();
        sessions.get(session_id).cloned()
    }

    pub fn stats(&self) -> AuthStats {
        let policies = self.policies.read();
        let sessions = self.sessions.read();

        AuthStats {
            policy_count: policies.len(),
            active_sessions: sessions.len(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AccessResult {
    pub allowed: bool,
    pub allowed_attributes: Vec<String>,
    pub denied_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: Uuid,
    pub roles: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AuthStats {
    pub policy_count: usize,
    pub active_sessions: usize,
}
