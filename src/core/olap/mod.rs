//! OLAP Engine - Multi-dimensional Analysis
//!
//! Core capabilities:
//! - Data cube construction
//! - Drill-down, roll-up, slice, dice operations
//! - Multi-dimensional aggregation

use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, BTreeMap};
use parking_lot::RwLock;
use crate::core::schema::*;

pub struct OlapEngine {
    cubes: RwLock<HashMap<String, DataCube>>,
}

impl OlapEngine {
    pub fn new() -> Self {
        Self {
            cubes: RwLock::new(HashMap::new()),
        }
    }

    // =========================================================================
    // Data Cube Management
    // =========================================================================

    /// Create a new data cube
    pub fn create_cube(&self, name: &str, dimensions: Vec<Dimension>, measures: Vec<Measure>) -> DataCube {
        let cube = DataCube {
            name: name.to_string(),
            dimensions,
            measures,
            cells: HashMap::new(),
            created_at: Utc::now(),
        };

        let mut cubes = self.cubes.write();
        cubes.insert(name.to_string(), cube.clone());

        cube
    }

    /// Get a data cube
    pub fn get_cube(&self, name: &str) -> Option<DataCube> {
        let cubes = self.cubes.read();
        cubes.get(name).cloned()
    }

    /// Aggregate data into the cube
    pub fn aggregate_into_cube(
        &self,
        cube_name: &str,
        dimension_values: Vec<String>,
        measure_values: HashMap<String, f64>,
    ) -> Result<()> {
        let mut cubes = self.cubes.write();
        let cube = cubes.get_mut(cube_name)
            .ok_or_else(|| anyhow::anyhow!("Cube not found"))?;

        let coord = CubeCoord(dimension_values);
        let cell = cube.cells.entry(coord).or_insert_with(|| AggregatedCell {
            dimension_values: dimension_values.clone(),
            measure_values: HashMap::new(),
            count: 0,
        });

        // Update measures
        for (measure_name, value) in measure_values {
            let entry = cell.measure_values.entry(measure_name).or_insert(0.0);
            *entry += value;
        }
        cell.count += 1;

        Ok(())
    }

    // =========================================================================
    // OLAP Operations
    // =========================================================================

    /// Drill down - from summary to detail
    pub fn drill_down(
        &self,
        cube_name: &str,
        path: &[String],
    ) -> Result<OlapResult> {
        let cubes = self.cubes.read();
        let cube = cubes.get(cube_name)
            .ok_or_else(|| anyhow::anyhow!("Cube not found"))?;

        // Find the dimension at the given path depth
        if path.len() >= cube.dimensions.len() {
            return Ok(OlapResult::default());
        }

        let target_dimension = &cube.dimensions[path.len()];

        // Aggregate cells at this level
        let mut aggregated: HashMap<String, HashMap<String, f64>> = HashMap::new();

        for cell in cube.cells.values() {
            // Use dimension values up to the target level
            let key = cell.dimension_values[..path.len()].join("|");

            let entry = aggregated.entry(key).or_default();
            for (measure, value) in &cell.measure_values {
                let measure_entry = entry.entry(measure.clone()).or_insert(0.0);
                *measure_entry += value;
            }
        }

        Ok(OlapResult {
            cube_name: cube_name.to_string(),
            operation: "drill_down".to_string(),
            data: aggregated,
            dimensions: cube.dimensions.clone(),
        })
    }

    /// Roll up - from detail to summary
    pub fn roll_up(
        &self,
        cube_name: &str,
        group_by: &[String],
    ) -> Result<OlapResult> {
        let cubes = self.cubes.read();
        let cube = cubes.get(cube_name)
            .ok_or_else(|| anyhow::anyhow!("Cube not found"))?;

        // Find dimension indices
        let dim_indices: Vec<usize> = group_by.iter()
            .filter_map(|name| cube.dimensions.iter().position(|d| &d.name == name))
            .collect();

        // Aggregate
        let mut aggregated: HashMap<String, HashMap<String, f64>> = HashMap::new();

        for cell in cube.cells.values() {
            let key: String = dim_indices.iter()
                .map(|&i| cell.dimension_values.get(i).unwrap_or(&"__total__".to_string()).clone())
                .collect::<Vec<_>>()
                .join("|");

            let entry = aggregated.entry(key).or_default();
            for (measure, value) in &cell.measure_values {
                let measure_entry = entry.entry(measure.clone()).or_insert(0.0);
                *measure_entry += value;
            }
        }

        Ok(OlapResult {
            cube_name: cube_name.to_string(),
            operation: "roll_up".to_string(),
            data: aggregated,
            dimensions: cube.dimensions.iter().filter(|d| dim_indices.contains(&d.name)).cloned().collect(),
        })
    }

    /// Slice - fix a dimension to a specific value
    pub fn slice(
        &self,
        cube_name: &str,
        dimension: &str,
        value: &str,
    ) -> Result<OlapResult> {
        let cubes = self.cubes.read();
        let cube = cubes.get(cube_name)
            .ok_or_else(|| anyhow::anyhow!("Cube not found"))?;

        let dim_idx = cube.dimensions.iter()
            .position(|d| &d.name == dimension)
            .ok_or_else(|| anyhow::anyhow!("Dimension not found"))?;

        let mut sliced: HashMap<String, HashMap<String, f64>> = HashMap::new();

        for cell in cube.cells.values() {
            if cell.dimension_values.get(dim_idx) == Some(&value.to_string()) {
                let key = cell.dimension_values.iter()
                    .enumerate()
                    .filter(|(i, _)| *i != dim_idx)
                    .map(|(_, v)| v.clone())
                    .collect::<Vec<_>>()
                    .join("|");

                let entry = sliced.entry(key).or_default();
                for (measure, value) in &cell.measure_values {
                    let measure_entry = entry.entry(measure.clone()).or_insert(0.0);
                    *measure_entry += value;
                }
            }
        }

        Ok(OlapResult {
            cube_name: cube_name.to_string(),
            operation: format!("slice({}={})", dimension, value),
            data: sliced,
            dimensions: cube.dimensions.clone(),
        })
    }

    /// Dice - select a subset by applying filters
    pub fn dice(
        &self,
        cube_name: &str,
        filters: &[(String, String)],  // (measure, value)
    ) -> Result<OlapResult> {
        let cubes = self.cubes.read();
        let cube = cubes.get(cube_name)
            .ok_or_else(|| anyhow::anyhow!("Cube not found"))?;

        let mut diced: HashMap<String, HashMap<String, f64>> = HashMap::new();

        for cell in cube.cells.values() {
            // Check if cell matches all filters
            let matches = filters.iter().all(|(measure, min_value)| {
                cell.measure_values.get(measure)
                    .map(|v| v >= &min_value.parse::<f64>().unwrap_or(0.0))
                    .unwrap_or(false)
            });

            if matches {
                let key = cell.dimension_values.join("|");
                diced.insert(key, cell.measure_values.clone());
            }
        }

        Ok(OlapResult {
            cube_name: cube_name.to_string(),
            operation: "dice".to_string(),
            data: diced,
            dimensions: cube.dimensions.clone(),
        })
    }

    pub fn stats(&self) -> OlapStats {
        let cubes = self.cubes.read();
        OlapStats {
            cube_count: cubes.len(),
            total_cells: cubes.values().map(|c| c.cells.len()).sum(),
        }
    }
}

// ============================================================================
// Supporting Types
// ============================================================================

#[derive(Debug, Clone)]
pub struct DataCube {
    pub name: String,
    pub dimensions: Vec<Dimension>,
    pub measures: Vec<Measure>,
    pub cells: HashMap<CubeCoord, AggregatedCell>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Dimension {
    pub name: String,
    pub hierarchy: Vec<String>,
    pub levels: Vec<DimLevel>,
}

#[derive(Debug, Clone)]
pub struct DimLevel {
    pub name: String,
    pub cardinality: usize,
}

#[derive(Debug, Clone)]
pub struct Measure {
    pub name: String,
    pub aggregation: AggregationType,
    pub source_field: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CubeCoord(Vec<String>);

impl std::ops::Deref for CubeCoord {
    type Target = Vec<String>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct AggregatedCell {
    pub dimension_values: Vec<String>,
    pub measure_values: HashMap<String, f64>,
    pub count: u64,
}

#[derive(Debug, Clone, Default)]
pub struct OlapResult {
    pub cube_name: String,
    pub operation: String,
    pub data: HashMap<String, HashMap<String, f64>>,
    pub dimensions: Vec<Dimension>,
}

#[derive(Debug, Clone)]
pub struct OlapStats {
    pub cube_count: usize,
    pub total_cells: usize,
}
