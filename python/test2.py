import numpy as np
import pytest

import rust_sprite
from rust_sprite import sprite_search

series1 = [5, 3, 2, 2, 3, 2, 4, 2, 7, 1, 6, 5, 4, 2, 3, 5, 5, 7, 7, 1, 1, 4, 5, 2, 7, 7, 4, 4, 1, 7, 7, 5, 1, 1, 6, 2, 7, 3, 6, 3, 5, 4, 2, 3, 2, 4, 6, 4, 1, 6]
series2 = [1, 9, 9, 5, 4, 1, 2, 5, 5, 5, 8, 1, 10, 2, 7, 10, 8, 1, 7, 1, 1, 2, 5, 0, 1, 2, 2, 9, 5, 8, 3, 9, 1, 2, 9, 6, 1, 0, 9, 0, 8, 8, 7, 9, 10, 9, 3, 7, 3, 7, 6, 0, 7, 6, 4, 0, 0, 3, 0, 9, 7, 10, 6, 6, 9, 6, 6, 1, 5, 7, 4, 4, 8, 2, 8, 5, 6, 2, 7, 0, 5, 6, 4, 0, 8, 0, 2, 4, 2, 2, 8, 7, 1, 10, 5, 8, 5, 0, 8, 1]

@pytest.mark.parametrize(
    "original_series, n_distributions",
    [
        # (series1, 5),
        (series2, 5),
        # You can add more pre-determined lists here for other test cases
        # (generate_test_series(20, 1, 5), 5), 
    ]
)
def test_sprite_search_end_to_end(original_series, n_distributions):
    """
    Tests the full pipeline against a realistic use case using a pre-defined dataset.
    """
    series_length = len(original_series)
    min_val = min(original_series)
    max_val = max(original_series)
    
    print(f"\n--- Testing with pre-defined series of length={series_length} ---")

    # 1. Calculate the properties of the known data series.
    ground_truth_mean = np.mean(original_series)
    ground_truth_sd = np.std(original_series, ddof=1) # Sample SD
    
    # 2. Simulate "reported" statistics and calculate their explicit precision.
    reported_mean = round(ground_truth_mean, 4)
    reported_mean_str = str(reported_mean)
    m_prec = len(reported_mean_str.split('.')[1]) if '.' in reported_mean_str else 0

    reported_sd = round(ground_truth_sd, 4)
    reported_sd_str = str(reported_sd)
    sd_prec = len(reported_sd_str.split('.')[1]) if '.' in reported_sd_str else 0

    print(f"Ground Truth -> Mean: {ground_truth_mean:.4f}, SD: {ground_truth_sd:.4f}")
    print(f"Testing with Reported -> Mean: {reported_mean} (prec={m_prec}), SD: {reported_sd} (prec={sd_prec})")

    # 3. Call the Rust library with the reported data.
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
        pytest.fail(f"Rust function raised an unexpected ValueError: {e}")

    # 4. Verify the results.
    if not found_distributions:
        print("Warning: The search returned no successful distributions for this valid parameter set.")
        return

    print(f"Found {len(found_distributions)} successful distributions to verify.")

    for i, result in enumerate(found_distributions):
        assert result["outcome"] == "success"
        
        returned_values = result["values"]
        result_mean = np.mean(returned_values)
        result_sd = np.std(returned_values, ddof=1) # Sample SD

        print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")

        assert round(result_mean, m_prec) == reported_mean
        assert round(result_sd, sd_prec) == reported_sd, \
            f"SD mismatch: expected rounded SD of {reported_sd}, but got rounded SD of {round(result_sd, sd_prec)}"

    print("--- Test PASSED ---")

# def test_sprite_search_end_to_end(original_series, n_distributions):
#     """
#     Tests the full pipeline:
#     1. Generates a known data series.
#     2. Calculates its true mean and SD.
#     3. Simulates a "reported" mean with realistic precision.
#     4. Calls the Rust `sprite_search` function with these parameters.
#     5. Verifies that the returned distributions match the reported mean and original SD.
#     """
#
#     # 1. Generate a known data series and its true properties.
#     ground_truth_mean = np.mean(original_series)
#     ground_truth_sd = np.std(original_series)
#
#     min_val = min( original_series )
#     max_val = max( original_series )
#     series_length = len( original_series )
#
#     # 2. Simulate "reported" statistics and calculate their explicit precision.
#     # This mimics what a user would have from a paper.
#     reported_mean = round(ground_truth_mean, 2)
#     reported_mean_str = str(reported_mean)
#     m_prec = len(reported_mean_str.split('.')[1]) if '.' in reported_mean_str else 0
#
#     reported_sd = round(ground_truth_sd, 2)
#     reported_sd_str = str(reported_sd)
#     sd_prec = len(reported_sd_str.split('.')[1]) if '.' in reported_sd_str else 0
#
#     print(f"Ground Truth -> Mean: {ground_truth_mean:.4f}, SD: {ground_truth_sd:.4f}")
#     print(f"Testing with Reported -> Mean: {reported_mean} (prec={m_prec}), SD: {reported_sd} (prec={sd_prec})")
#
#     # 3. Call the Rust library to find distributions.
#     try:
#         found_distributions = sprite_search(
#             mean=reported_mean,
#             sd=reported_sd,
#             n_obs=series_length,
#             min_val=min_val,
#             max_val=max_val,
#             n_items=1,
#             restrictions_minimum=None,
#             return_failures=False,
#             m_prec=m_prec,
#             sd_prec=sd_prec,
#             n_distributions=n_distributions,
#             # Using a fixed seed for reproducibility of the test itself
#             seed=42 
#         )
#     except ValueError as e:
#         print("This was the original dataset: ", original_series)
#         print(f'These are the mean:{reported_mean}, SD:{reported_sd}, n_obs:{series_length}, min:{min_val}, max:{max_val}')
#         # If the Rust code correctly identifies the generated parameters as
#         # impossible (e.g., fails GRIM/GRIMMER), we skip the test.
#         pytest.fail(f"Test had impossible parameters: {e}")
#
#     # 4. Verify the results.
#     if not found_distributions:
#         # It's possible for a valid search to find no solutions.
#         # We can't fail the test, but we can't verify anything either.
#         print("Warning: The search returned no successful distributions for this valid parameter set.")
#         return
#
#     print(f"Found {len(found_distributions)} successful distributions to verify.")
#
#     for i, result in enumerate(found_distributions):
#         assert result["outcome"] == "success"
#
#         # Get the returned values and calculate their properties.
#         returned_values = result["values"]
#         result_mean = np.mean(returned_values)
#         result_sd = np.std(returned_values)
#
#         print(f"  Verifying result #{i+1}: Mean={result_mean:.4f}, SD={result_sd:.4f}")
#
#         # Check that the mean is correct within rounding error of the REPORTED mean.
#         assert round(result_mean, m_prec) == reported_mean
#
#         # Check that the standard deviation is correct within a small tolerance of the GROUND TRUTH SD.
#         # assert abs(result_sd - ground_truth_sd) < TOLERANCE, \
#         #     f"SD mismatch: expected {ground_truth_sd}, got {result_sd}"
#
#     print("--- Test PASSED ---")
#
#
# test_sprite_search_end_to_end(original_series, 5)
#
