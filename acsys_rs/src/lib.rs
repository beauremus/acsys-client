use once_cell::sync::Lazy;
use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;

mod acsys_graphql;
mod auth;


static RUNTIME: Lazy<Runtime> = Lazy::new(|| Runtime::new().unwrap());

// Device structure
#[pyclass]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    #[pyo3(get, set)]
    pub drf: String,
    #[pyo3(get, set)]
    pub value: String,
    #[pyo3(get, set)]
    pub timestamp: f64,
}

// Response structure
#[pymethods]
impl DataPoint {
    #[new]
    fn new(drf: String, value: String, timestamp: f64) -> Self {
        DataPoint { drf, value, timestamp }
    }

    fn __str__(&self) -> String {
        format!("DataPoint(drf={}, value={}, timestamp={})", self.drf, self.value, self.timestamp)
    }

    fn __repr__(&self) -> String {
        self.__str__()
    }
}

/// Gets a single data point for a given DRF string.
#[pyfunction]
fn get_data_point(drf: String) -> PyResult<DataPoint> {
    let token = auth::get_token().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let result = RUNTIME.block_on(async {
        acsys_graphql::read_devices(drf.clone(), token).await
    });

    match result {
        Ok(data_points) => {
            if let Some(data_point) = data_points.into_iter().next() {
                Ok(data_point)
            } else {
                Err(pyo3::exceptions::PyValueError::new_err("No data returned for DRF"))
            }
        }
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(format!("Failed to fetch data: {:?}", e))),
    }
}

/// Gets a list of data points for a given list of DRF strings.
#[pyfunction]
fn get_data_points(drfs: Vec<String>) -> PyResult<Vec<DataPoint>> {
    let token = auth::get_token().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let result = RUNTIME.block_on(async {
        let mut futures = Vec::new();

        for drf in drfs {
            futures.push(acsys_graphql::read_devices(drf, token.clone()));
        }

        futures::future::join_all(futures).await
    });

    let mut data_points = Vec::new();

    for res in result {
        match res {
            Ok(dps) => {
                data_points.extend(dps);
            }
            Err(e) => {
                return Err(pyo3::exceptions::PyValueError::new_err(format!("Failed to fetch data: {:?}", e)));
            }
        }
    }
    Ok(data_points)
}

/// Define Python components here
#[pymodule]
fn acsys(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(get_data_point, m)?)?;
    m.add_function(wrap_pyfunction!(get_data_points, m)?)?;
    m.add_class::<DataPoint>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_data_point_real() {
        // This test requires a valid ACSYS_JWT environment variable.
        if std::env::var("ACSYS_JWT").is_ok() {
            let drf = "G:SCTIME@P,1000".to_string();
            let result = get_data_point(drf.clone());
            assert!(result.is_ok());
            let data_point = result.unwrap();
            assert_eq!(data_point.drf, drf);
        } else {
            println!("Skipping test_get_data_point_real because ACSYS_JWT is not set.");
        }
    }

    #[test]
    fn test_get_data_points_real() {
        // This test requires a valid ACSYS_JWT environment variable.
        if std::env::var("ACSYS_JWT").is_ok() {
            let drfs = vec!["G:SCTIME@P,1000".to_string(), "M:OUTTMP@P,1000".to_string()];
            let result = get_data_points(drfs.clone());
            assert!(result.is_ok());
            let data_points = result.unwrap();
            assert_eq!(data_points.len(), 2);
            assert_eq!(data_points[0].drf, drfs[0]);
            assert_eq!(data_points[1].drf, drfs[1]);
        } else {
            println!("Skipping test_get_data_points_real because ACSYS_JWT is not set.");
        }
    }
}
