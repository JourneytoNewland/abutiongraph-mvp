//! Temporal Aggregation Engine
//!
//! Core capabilities:
//! - Time window aggregation (YEAR, MONTH, DAY, HOUR, MINUTE)
//! - Sliding window computation
//! - Entity state evolution tracking
//! - Zero-ETL native time series

use uuid::Uuid;
use chrono::{DateTime, Utc, Duration, Timelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, BTreeMap};
use std::sync::Arc;
use parking_lot::RwLock;
use anyhow::{Result, anyhow};
use crate::core::schema::*;

// ============================================================================
// Temporal Engine
// ============================================================================

/// Temporal Aggregation Engine - Native time series processing
pub struct TemporalEngine {
    windows: RwLock<HashMap<WindowKey, SlidingWindow>>,
    states: RwLock<HashMap<Uuid, Vec<TemporalState>>>,  // entity_id -> states
    cache: RwLock<lru_cache::LruCache<AggregationKey, AggregatedResult>>,
}

impl TemporalEngine {
    pub fn new() -> Self {
        Self {
            windows: RwLock::new(HashMap::new()),
            states: RwLock::new(HashMap::new()),
            cache: RwLock::new(lru_cache::LruCache::new(10000)),
        }
    }

    // =========================================================================
    // Time Window Operations
    // =========================================================================

    /// Create a time window for an entity
    pub fn create_window(
        &self,
        entity_id: Uuid,
        time_field: &str,
        granularity: TimeGranularity,
        start_time: DateTime<Utc>,
        end_time: Option<DateTime<Utc>>,
    ) -> WindowKey {
        let key = WindowKey {
            entity_id,
            time_field: time_field.to_string(),
            granularity,
            window_start: self.align_to_window(start_time, granularity),
            window_end: end_time.unwrap_or_else(|| self.next_window_end(start_time, granularity)),
        };

        let mut windows = self.windows.write();
        windows.entry(key.clone()).or_insert_with(|| SlidingWindow {
            key: key.clone(),
            data_points: Vec::new(),
            aggregated_values: HashMap::new(),
        });

        key
    }

    /// Add a data point to time window
    pub fn add_data_point(
        &self,
        entity_id: Uuid,
        time_field: &str,
        granularity: TimeGranularity,
        timestamp: DateTime<Utc>,
        value_field: &str,
        value: f64,
    ) {
        let window_start = self.align_to_window(timestamp, granularity);
        let key = WindowKey {
            entity_id,
            time_field: time_field.to_string(),
            granularity,
            window_start,
            window_end: self.next_window_end(timestamp, granularity),
        };

        let mut windows = self.windows.write();
        let window = windows.entry(key).or_insert_with(|| SlidingWindow {
            key: key.clone(),
            data_points: Vec::new(),
            aggregated_values: HashMap::new(),
        });

        window.data_points.push(DataPoint {
            timestamp,
            value_field: value_field.to_string(),
            value,
        });

        // Update aggregated values
        self.update_aggregation(window, value_field, value);
    }

    fn update_aggregation(&self, window: &mut SlidingWindow, value_field: &str, value: f64) {
        let agg = window.aggregated_values.entry(value_field.to_string()).or_insert_with(|| {
            AggregatedValue {
                count: 0,
                sum: 0.0,
                min: f64::MAX,
                max: f64::MIN,
                values: Vec::new(),
            }
        });

        agg.count += 1;
        agg.sum += value;
        agg.min = agg.min.min(value);
        agg.max = agg.max.max(value);
        agg.values.push(value);
    }

    /// Get aggregated result for a time window
    pub fn aggregate(
        &self,
        entity_id: Uuid,
        time_field: &str,
        granularity: TimeGranularity,
        agg_type: AggregationType,
        value_field: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> AggregatedResult {
        let cache_key = AggregationKey {
            entity_id,
            granularity,
            agg_type: agg_type.clone(),
            value_field: value_field.to_string(),
            window_start: start_time,
            window_end: end_time,
        };

        // Check cache
        {
            let cache = self.cache.read();
            if let Some(cached) = cache.get(&cache_key) {
                return cached.clone();
            }
        }

        // Compute aggregation
        let window_key = WindowKey {
            entity_id,
            time_field: time_field.to_string(),
            granularity,
            window_start: self.align_to_window(start_time, granularity),
            window_end: end_time,
        };

        let windows = self.windows.read();
        let result = if let Some(window) = windows.get(&window_key) {
            if let Some(agg) = window.aggregated_values.get(value_field) {
                let value = match agg_type {
                    AggregationType::SUM => agg.sum,
                    AggregationType::AVG => agg.sum / agg.count as f64,
                    AggregationType::COUNT => agg.count as f64,
                    AggregationType::MIN => agg.min,
                    AggregationType::MAX => agg.max,
                    AggregationType::MEDIAN => {
                        let mut values = agg.values.clone();
                        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        let mid = values.len() / 2;
                        if values.len() % 2 == 0 {
                            (values[mid - 1] + values[mid]) / 2.0
                        } else {
                            values[mid]
                        }
                    }
                    AggregationType::P90 => Self::percentile(&agg.values, 0.90),
                    AggregationType::P99 => Self::percentile(&agg.values, 0.99),
                };

                AggregatedResult {
                    entity_id,
                    value_field: value_field.to_string(),
                    agg_type,
                    value,
                    window_start,
                    window_end: end_time,
                    sample_count: agg.count,
                }
            } else {
                return AggregatedResult::default();
            }
        } else {
            return AggregatedResult::default();
        };

        // Cache result
        {
            let mut cache = self.cache.write();
            cache.insert(cache_key, result.clone());
        }

        result
    }

    fn percentile(values: &[f64], p: f64) -> f64 {
        if values.is_empty() {
            return 0.0;
        }
        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = (p * sorted.len() as f64).floor() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    fn align_to_window(&self, time: DateTime<Utc>, granularity: TimeGranularity) -> DateTime<Utc> {
        let date = time.date_naive();
        let time_of_day = time.time();

        match granularity {
            TimeGranularity::YEAR => {
                Utc.from_utc_datetime(&date.with_year(date.year()).unwrap().and_hms_opt(0, 0, 0).unwrap())
            }
            TimeGranularity::MONTH => {
                Utc.from_utc_datetime(&date.with_day(1).unwrap().and_hms_opt(0, 0, 0).unwrap())
            }
            TimeGranularity::DAY => {
                Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap())
            }
            TimeGranularity::HOUR => {
                Utc.from_utc_datetime(&date.and_hms_opt(time_of_day.hour() as u32, 0, 0).unwrap())
            }
            TimeGranularity::MINUTE => {
                Utc.from_utc_datetime(&date.and_hms_opt(
                    time_of_day.hour() as u32,
                    time_of_day.minute(),
                    0,
                ).unwrap())
            }
        }
    }

    fn next_window_end(&self, time: DateTime<Utc>, granularity: TimeGranularity) -> DateTime<Utc> {
        let duration = match granularity {
            TimeGranularity::YEAR => Duration::days(365),
            TimeGranularity::MONTH => Duration::days(30),
            TimeGranularity::DAY => Duration::days(1),
            TimeGranularity::HOUR => Duration::hours(1),
            TimeGranularity::MINUTE => Duration::minutes(1),
        };
        time + duration
    }

    // =========================================================================
    // Entity State Evolution
    // =========================================================================

    /// Record entity state at a point in time
    pub fn record_state(
        &self,
        entity_id: Uuid,
        timestamp: DateTime<Utc>,
        attributes: HashMap<String, f64>,
    ) -> TemporalState {
        let state = TemporalState {
            timestamp,
            aggregated_values: attributes,
            version: self.get_next_version(entity_id),
        };

        let mut states = self.states.write();
        states.entry(entity_id).or_insert_with(Vec::new).push(state.clone());

        state
    }

    fn get_next_version(&self, entity_id: Uuid) -> u64 {
        let states = self.states.read();
        states.get(&entity_id)
            .map(|s| s.len() as u64)
            .unwrap_or(0) + 1
    }

    /// Get temporal evolution of an entity
    pub fn get_evolution(&self, entity_id: Uuid) -> Vec<TemporalState> {
        let states = self.states.read();
        states.get(&entity_id).cloned().unwrap_or_default()
    }

    /// Get states within a time range
    pub fn get_states_in_range(
        &self,
        entity_id: Uuid,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<TemporalState> {
        let states = self.states.read();
        states.get(&entity_id)
            .map(|s| {
                s.iter()
                    .filter(|state| state.timestamp >= start && state.timestamp <= end)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    // =========================================================================
    // Multi-dimensional OLAP
    // =========================================================================

    /// Perform multi-dimensional aggregation
    pub fn olap_aggregate(
        &self,
        entity_ids: &[Uuid],
        dimensions: &[(String, String)],  // (attribute_name, value)
        granularity: TimeGranularity,
        agg_type: AggregationType,
        value_field: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Vec<OlapResult> {
        let mut results = Vec::new();

        // Group entities by dimensions
        let mut dimension_groups: HashMap<String, Vec<Uuid>> = HashMap::new();
        let dim_key = dimensions.iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("|");

        for entity_id in entity_ids {
            dimension_groups.entry(dim_key.clone()).or_default().push(*entity_id);
        }

        // Aggregate each group
        for (dim_key, group_ids) in dimension_groups {
            let mut total_value = 0.0;
            let mut total_count = 0u64;

            for entity_id in group_ids {
                let result = self.aggregate(
                    *entity_id,
                    "timestamp",
                    granularity,
                    agg_type.clone(),
                    value_field,
                    start_time,
                    end_time,
                );
                total_value += result.value;
                total_count += result.sample_count;
            }

            results.push(OlapResult {
                dimensions: dim_key,
                value: total_value,
                count: total_count,
            });
        }

        results
    }

    // =========================================================================
    // Stats
    // =========================================================================

    pub fn stats(&self) -> TemporalStats {
        let windows = self.windows.read();
        let states = self.states.read();

        TemporalStats {
            window_count: windows.len(),
            entity_count: states.len(),
            total_data_points: windows.values().map(|w| w.data_points.len()).sum(),
        }
    }
}

// ============================================================================
// Supporting Types
// ============================================================================

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct WindowKey {
    pub entity_id: Uuid,
    pub time_field: String,
    pub granularity: TimeGranularity,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SlidingWindow {
    pub key: WindowKey,
    pub data_points: Vec<DataPoint>,
    pub aggregated_values: HashMap<String, AggregatedValue>,
}

#[derive(Debug, Clone)]
pub struct DataPoint {
    pub timestamp: DateTime<Utc>,
    pub value_field: String,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct AggregatedValue {
    pub count: u64,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedResult {
    pub entity_id: Uuid,
    pub value_field: String,
    pub agg_type: AggregationType,
    pub value: f64,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub sample_count: u64,
}

impl Default for AggregatedResult {
    fn default() -> Self {
        Self {
            entity_id: Uuid::nil(),
            value_field: String::new(),
            agg_type: AggregationType::SUM,
            value: 0.0,
            window_start: Utc::now(),
            window_end: Utc::now(),
            sample_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalState {
    pub timestamp: DateTime<Utc>,
    pub aggregated_values: HashMap<String, f64>,
    pub version: u64,
}

#[derive(Debug, Clone)]
pub struct AggregationKey {
    pub entity_id: Uuid,
    pub granularity: TimeGranularity,
    pub agg_type: AggregationType,
    pub value_field: String,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
}

impl PartialEq for AggregationKey {
    fn eq(&self, other: &Self) -> bool {
        self.entity_id == other.entity_id &&
        self.granularity == other.granularity &&
        self.agg_type == other.agg_type &&
        self.value_field == other.value_field &&
        self.window_start == other.window_start &&
        self.window_end == other.window_end
    }
}

impl Eq for AggregationKey {}

impl std::hash::Hash for AggregationKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.entity_id.hash(state);
        self.granularity.hash(state);
        self.agg_type.hash(state);
        self.value_field.hash(state);
        self.window_start.hash(state);
        self.window_end.hash(state);
    }
}

#[derive(Debug, Clone)]
pub struct OlapResult {
    pub dimensions: String,
    pub value: f64,
    pub count: u64,
}

#[derive(Debug, Clone)]
pub struct TemporalStats {
    pub window_count: usize,
    pub entity_count: usize,
    pub total_data_points: usize,
}

// Simple LRU Cache implementation
mod lru_cache {
    use std::collections::VecDeque;
    use std::hash::Hash;
    use std::collections::HashMap;

    pub struct LruCache<K, V> {
        capacity: usize,
        map: HashMap<K, V>,
        order: VecDeque<K>,
    }

    impl<K: Hash + Eq + Clone, V: Clone> LruCache<K, V> {
        pub fn new(capacity: usize) -> Self {
            Self {
                capacity,
                map: HashMap::new(),
                order: VecDeque::new(),
            }
        }

        pub fn get(&self, key: &K) -> Option<V> {
            self.map.get(key).cloned()
        }

        pub fn insert(&mut self, key: K, value: V) {
            if let Some(old) = self.map.get(&key) {
                // Update existing
                self.order.retain(|k| k != key);
                self.order.push_back(key.clone());
                self.map.insert(key, value);
                return;
            }

            if self.map.len() >= self.capacity {
                // Evict LRU
                if let Some(lru) = self.order.pop_front() {
                    self.map.remove(&lru);
                }
            }

            self.map.insert(key.clone(), value);
            self.order.push_back(key);
        }
    }
}
