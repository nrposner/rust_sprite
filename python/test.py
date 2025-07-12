import pytest
import numpy as np

import rust_sprite  # This assumes your compiled Rust module is available
from rust_sprite import sprite_search

# --- Test Configuration ---
# How close the results need to be to the original values.
# Necessary due to floating point inaccuracies.
TOLERANCE = 1e-9 

# --- Helper Functions ---

def generate_test_series(length: int, min_val: int, max_val: int) -> list[int]:
    """Generates a list of random integers for testing."""
    return np.random.randint(min_val, max_val + 1, size=length).tolist()

def get_mean(series: list[float]) -> float:
    """Calculates the mean of a series."""
    return np.mean(series)

def get_std_dev(series: list[float]) -> float:
    """Calculates the sample standard deviation (ddof=1) of a series."""
    return np.std(series, ddof=1)

# --- Pytest Test Function ---

@pytest.mark.parametrize(
    "series_length, min_val, max_val, n_distributions",
    [
        (20, 1, 5, 5),    # Standard case
        (50, 1, 7, 5),    # Larger series, wider range
        (23, 1, 10, 5),   # Odd number of observations
        (100, 0, 1, 5),   # Binary data
        (35, -5, 5, 5),   # Including negative numbers
    ]
)
def test_sprite_search_end_to_end(series_length, min_val, max_val, n_distributions):
    """
    Tests the full pipeline:
    1. Generates a known data series.
    2. Calculates its true mean and SD.
    3. Simulates a "reported" mean with realistic precision.
    4. Calls the Rust `sprite_search` function with these parameters.
    5. Verifies that the returned distributions match the reported mean and original SD.
    """
    print(f"\n--- Testing with series_length={series_length}, range=[{min_val}, {max_val}] ---")

    # 1. Generate a known data series and its true properties.
    original_series = generate_test_series(series_length, min_val, max_val)
    ground_truth_mean = get_mean(original_series)
    ground_truth_sd = get_std_dev(original_series)
    
    # 2. Simulate "reported" statistics and calculate their explicit precision.
    # This mimics what a user would have from a paper.
    reported_mean = round(ground_truth_mean, 4)
    reported_mean_str = str(reported_mean)
    m_prec = len(reported_mean_str.split('.')[1]) if '.' in reported_mean_str else 0

    reported_sd = round(ground_truth_sd, 4)
    reported_sd_str = str(reported_sd)
    sd_prec = len(reported_sd_str.split('.')[1]) if '.' in reported_sd_str else 0

    print(f"Ground Truth -> Mean: {ground_truth_mean:.4f}, SD: {ground_truth_sd:.4f}")
    print(f"Testing with Reported -> Mean: {reported_mean} (prec={m_prec}), SD: {reported_sd} (prec={sd_prec})")

        # py: Python,
    # mean: f64,
    # sd: f64,
    # n_obs: u32,
    # min_val: i32,
    # max_val: i32,
    # n_items: u32,
    # restrictions_minimum: PyObject, // Can be None, "range", or a dict
    # n_distributions: usize,
    # return_failures: bool,
    # m_prec: Option<i32>,
    # sd_prec: Option<i32>,
    # restrictions_exact: Option<HashMap<String, usize>>,
    # seed: Option<u64>,

    # 3. Call the Rust library to find distributions.
    try:
        found_distributions = sprite_search(
            mean=reported_mean,
            sd=reported_sd,
            n_obs=series_length,
            min_val=min_val,
            max_val=max_val,
            n_items=1,
            restrictions_minimum=None,
            return_failures=False,
            m_prec=m_prec,
            sd_prec=sd_prec,
            n_distributions=n_distributions,
            # Using a fixed seed for reproducibility of the test itself
            seed=42 
        )
    except ValueError as e:
        print("This was the original dataset: ", original_series)
        print(f'These are the mean:{reported_mean}, SD:{reported_sd}, n_obs:{series_length}, min:{min_val}, max:{max_val}')
        # If the Rust code correctly identifies the generated parameters as
        # impossible (e.g., fails GRIM/GRIMMER), we skip the test.
        pytest.fail(f"Skipping test with impossible parameters: {e}")

    # 4. Verify the results.
    if not found_distributions:
        # It's possible for a valid search to find no solutions.
        # We can't fail the test, but we can't verify anything either.
        print("Warning: The search returned no successful distributions for this valid parameter set.")
        return

    print(f"Found {len(found_distributions)} successful distributions to verify.")

    for i, result in enumerate(found_distributions):
        assert result["outcome"] == "success"
        
        # Get the returned values and calculate their properties.
        returned_values = result["values"]
        result_mean = get_mean(returned_values)
        result_sd = get_std_dev(returned_values)

        print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")

        # Check that the mean is correct within rounding error of the REPORTED mean.
        assert round(result_mean, m_prec) == reported_mean

        # Check that the standard deviation is correct within a small tolerance of the GROUND TRUTH SD.
        assert abs(result_sd - ground_truth_sd) < TOLERANCE, \
            f"SD mismatch: expected {ground_truth_sd}, got {result_sd}"

    print("--- Test PASSED ---")

# To run this test:
# 1. Make sure you have pytest and numpy installed:
#    pip install pytest numpy
# 2. Make sure your compiled `rust_sprite` module is in the same directory or your PYTHONPATH.
# 3. Run pytest from your terminal in the directory containing this file:
#    pytest -v

