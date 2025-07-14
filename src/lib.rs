pub mod grimmer;
pub mod sprite_types;
pub mod sprite;

use pyo3::prelude::*;
use std::collections::HashMap;
use rand::prelude::*;
use rand::rngs::StdRng;
use pyo3::prelude::Bound;
use pyo3::types::{PyDict, PyList};
use pyo3::wrap_pyfunction;
use crate::sprite::{find_possible_distributions, set_parameters, Outcome};
use crate::sprite_types::{RestrictionsOption, RestrictionsMinimum};

/// Rust-Sprite: A minimal Rust implementation of the SPRITE data reconstruction algorithm
///
/// Based on the rsprite2 CRAN R library by Lukas Wallrich.
/// Frontend API in Python 3; backend in Rust via PyO3 bindings.
///
/// Currently in early development.
#[pymodule(name = "rust_sprite")]
fn rust_sprite(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(sprite_search, module)?)?;
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (mean, sd, n_obs, min_val, max_val, n_items, restrictions_minimum, n_distributions, return_failures, m_prec=None, sd_prec=None, restrictions_exact=None, seed=None, dont_test=false))]
#[allow(clippy::too_many_arguments)]
fn sprite_search(
    py: Python,
    mean: f64,
    sd: f64,
    n_obs: u32,
    min_val: i32,
    max_val: i32,
    n_items: u32,
    restrictions_minimum: PyObject, // Can be None, "range", or a dict
    n_distributions: usize,
    return_failures: bool,
    m_prec: Option<i32>,
    sd_prec: Option<i32>,
    restrictions_exact: Option<HashMap<String, usize>>,
    seed: Option<u64>,
    dont_test: Option<bool>,
) -> PyResult<PyObject> {

    // --- 1. Parse Python arguments into Rust types ---
        let parsed_restrictions_exact = restrictions_exact.map(|py_map| {
            py_map.into_iter().map(|(k, v)| 
            (
                (k.parse::<f64>().unwrap_or(0.0) * 100.0).round() as i32, v)
        ).collect()
        });

        let restrictions_minimum_opt: RestrictionsOption = { // Block expression to handle multiple return types
            if restrictions_minimum.is_none(py) {
                RestrictionsOption::Null


            } else if let Ok(s) = restrictions_minimum.extract::<String>(py) {
                if s == "range" {
                    RestrictionsOption::Default 
                } else {
                    return Err(
                        pyo3::exceptions::PyValueError::new_err(
                            "If restrictions_minimum is a string, it must be 'range'"
                        )
                    ); 
                }

            } else if let Ok(py_map) = restrictions_minimum.extract::<HashMap<String, usize>>(py) {
                let rust_map = py_map.into_iter().map(
                    |(k, v)| (
                        (k.parse::<f64>().unwrap_or(0.0) * 100.0).round() as i32, v
                    )
                ).collect();
                let restrictions = Some(RestrictionsMinimum::new(rust_map));
                RestrictionsOption::Opt(restrictions)
            } else {
                return Err(pyo3::exceptions::PyValueError::new_err("restrictions_minimum must be None, 'range', or a dictionary"));
            }
        };

        let dont_test = dont_test.unwrap_or_default();

        // --- 2. Call `set_parameters` to validate inputs and create the params struct ---
        let params = set_parameters(
            mean, sd, n_obs, min_val, max_val, m_prec, sd_prec, n_items,
            parsed_restrictions_exact, restrictions_minimum_opt, dont_test,
        ).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    // --- 3. Run the main distribution search ---
    let mut rng: Box<dyn RngCore> = if let Some(seed_val) = seed {
        Box::new(StdRng::seed_from_u64(seed_val))
    } else {
        Box::new(rand::rng())
    };

    let results = find_possible_distributions(&params, n_distributions, return_failures, &mut rng);

    // --- 4. Convert Rust results into a Python-friendly format ---
    let py_results = PyList::empty(py);
    for res in results {
        let dict = PyDict::new(py);
        let outcome_str = match res.outcome {
            Outcome::Success => "success",
            Outcome::Failure => "failure",
        };
        dict.set_item("outcome", outcome_str)?;
        dict.set_item("values", res.values)?;
        dict.set_item("mean", res.mean)?;
        dict.set_item("sd", res.sd)?;
        dict.set_item("iterations", res.iterations)?;
        py_results.append(dict)?;
    }

    Ok(py_results.into())
}

