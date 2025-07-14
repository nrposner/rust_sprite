use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use rand::SeedableRng;
use rand::rngs::StdRng;


use rust_sprite::{
    sprite::{set_parameters, find_possible_distributions},
    sprite_types::RestrictionsOption,
};

pub fn mean(data: &[f64]) -> f64 {
    let sum: f64 = data.iter().sum();
    if data.is_empty() {
        0.0
    } else {
        sum / (data.len() as f64)
    }
}

pub fn std_dev(data: &[f64]) -> Option<f64> {
    let n = data.len();
    if n < 2 {
        return None;
    }

    let data_mean = mean(data);
    let variance = data.iter().map(|value| {
        let diff = value - data_mean;
        diff * diff
    }).sum::<f64>() / (n - 1) as f64; // Use n-1 for sample standard deviation

    Some(variance.sqrt())
}

fn run_sprite_benchmark(c: &mut Criterion) {
    c.bench_function("find_5_distributions_with_setup", |b| {
        b.iter(|| {
            let params = set_parameters(4.77, 3.2031, 100, 0, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_30_distributions_with_setup", |b| {
        b.iter(|| {
            let params = set_parameters(4.77, 3.2031, 100, 0, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(30), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_5_distributions_with_setup_300", |b| {
        b.iter(|| {
            let params = set_parameters(4.7367, 3.0788, 300, 0, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_30_distributions_with_setup_300", |b| {
        b.iter(|| {
            let params = set_parameters(4.7367, 3.0788, 300, 0, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(30), 
                black_box(false), 
                &mut rng
            )
        })
    });

    c.bench_function("find_100_distributions_with_setup_300x2", |b| {
        b.iter(|| {
            let params = set_parameters(9.4733, 6.1576, 300, 0, 20, None, None, 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(100), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_500_distributions_with_setup_300x2", |b| {
        b.iter(|| {
            let params = set_parameters(9.4733, 6.1576, 300, 0, 20, None, None, 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(500), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_1_distribution_with_setup_1000x2", |b| {
        b.iter(|| {
            let params = set_parameters(1.499, 0.500, 1000, 1, 2, None, Some(3), 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(1), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_5_distributions_with_setup_1000x50", |b| {
        b.iter(|| {

            let params = set_parameters(26.281, 14.6339, 1000, 1, 50, Some(3), None, 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_5_distributions_with_setup_1000x100", |b| {
        b.iter(|| {

            let params = set_parameters(50.9570, 28.7599, 1000, 1, 100, Some(4), None, 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_5_distributions_with_setup_5000x500", |b| {
        b.iter(|| {

            let params = set_parameters(247.7416, 145.7808, 5000, 1, 500, Some(4), None, 1, None, RestrictionsOption::Default, false).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    // c.bench_function("find_50_distributions_with_setup_5000x500", |b| {
    //     b.iter(|| {
    //
    //         let params = set_parameters(247.7416, 145.7808, 5000, 1, 500, Some(4), None, 1, None, RestrictionsOption::Default, true).unwrap();
    //
    //         let mut rng = StdRng::seed_from_u64(42);
    //
    //         find_possible_distributions(
    //             black_box(&params), 
    //             black_box(50), 
    //             black_box(false), 
    //             &mut rng
    //         )
    //     })
    // });
}


// These macros generate the necessary main function for the benchmark.
criterion_group!(benches, run_sprite_benchmark);
criterion_main!(benches);

