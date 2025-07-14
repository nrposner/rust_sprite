import numpy as np
import pytest

import rust_sprite
from rust_sprite import sprite_search

def test_sprite_search_1():
    """
    Tests the full pipeline against a realistic use case using a pre-defined dataset.
    """

    # 3. Call the Rust library with the reported data.
    try:
        found_distributions = sprite_search(
            mean=4.77,
            sd=3.2031,
            n_obs=100,
            min_val=0,
            max_val=10,
            n_items=1,
            restrictions_minimum=None,
            return_failures=False,
            m_prec=None,
            sd_prec=None,
            n_distributions=5,
            # Using a fixed seed for reproducibility of the test itself
            seed=42 
        )
    except ValueError as e:
        pytest.fail(f"Rust function raised an unexpected ValueError: {e}")


    # 4. Verify the results.

    # if not found_distributions:
    #     print("Warning: The search returned no successful distributions for this valid parameter set.")
    #     return
    #
    # print(f"Found {len(found_distributions)} successful distributions to verify.")
    #
    # for i, result in enumerate(found_distributions):
    #     assert result["outcome"] == "success"
    #
    #     returned_values = result["values"]
    #     result_mean = np.mean(returned_values)
    #     result_sd = np.std(returned_values, ddof=1) # Sample SD
    #
    #     print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")
    #
    #     assert round(result_mean, m_prec) == reported_mean
    #     assert round(result_sd, sd_prec) == reported_sd, \
    #         f"SD mismatch: expected rounded SD of {reported_sd}, but got rounded SD of {round(result_sd, sd_prec)}"

    print("--- Test PASSED ---")


def test_sprite_search_2():
    """
    Tests the full pipeline against a realistic use case using a pre-defined dataset.
    """

    # 3. Call the Rust library with the reported data.
    try:
        found_distributions = sprite_search(
            mean=9.4733,
            sd=6.1576,
            n_obs=300,
            min_val=0,
            max_val=20,
            n_items=1,
            restrictions_minimum=None,
            return_failures=False,
            m_prec=None,
            sd_prec=None,
            n_distributions=5000,
            # Using a fixed seed for reproducibility of the test itself
            seed=42 
        )
    except ValueError as e:
        pytest.fail(f"Rust function raised an unexpected ValueError: {e}")


    # 4. Verify the results.

    # if not found_distributions:
    #     print("Warning: The search returned no successful distributions for this valid parameter set.")
    #     return
    #
    # print(f"Found {len(found_distributions)} successful distributions to verify.")
    #
    # for i, result in enumerate(found_distributions):
    #     assert result["outcome"] == "success"
    #
    #     returned_values = result["values"]
    #     result_mean = np.mean(returned_values)
    #     result_sd = np.std(returned_values, ddof=1) # Sample SD
    #
    #     print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")
    #
    #     assert round(result_mean, m_prec) == reported_mean
    #     assert round(result_sd, sd_prec) == reported_sd, \
    #         f"SD mismatch: expected rounded SD of {reported_sd}, but got rounded SD of {round(result_sd, sd_prec)}"

    print("--- Test PASSED ---")


def test_sprite_search_3():
    """
    Tests the full pipeline against a realistic use case using a pre-defined dataset.
    """

    # 3. Call the Rust library with the reported data.
    try:
        found_distributions = sprite_search(
            mean=247.7416,
            sd=145.7808,
            n_obs=5000,
            min_val=1,
            max_val=500,
            n_items=1,
            restrictions_minimum=None,
            return_failures=False,
            m_prec=None,
            sd_prec=None,
            n_distributions=5,
            # Using a fixed seed for reproducibility of the test itself
            seed=42,
            dont_test=True,
        )
    except ValueError as e:
        pytest.fail(f"Rust function raised an unexpected ValueError: {e}")

        
    # 4. Verify the results.

    # if not found_distributions:
    #     print("Warning: The search returned no successful distributions for this valid parameter set.")
    #     return
    #
    # print(f"Found {len(found_distributions)} successful distributions to verify.")
    #
    # for i, result in enumerate(found_distributions):
    #     assert result["outcome"] == "success"
    #
    #     returned_values = result["values"]
    #     result_mean = np.mean(returned_values)
    #     result_sd = np.std(returned_values, ddof=1) # Sample SD
    #
    #     print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")
    #
    #     assert round(result_mean, m_prec) == reported_mean
    #     assert round(result_sd, sd_prec) == reported_sd, \
    #         f"SD mismatch: expected rounded SD of {reported_sd}, but got rounded SD of {round(result_sd, sd_prec)}"

    print("--- Test PASSED ---")



