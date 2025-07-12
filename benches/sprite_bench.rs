use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use rand::SeedableRng;
use rand::rngs::StdRng;


use rust_sprite::{
    sprite::{set_parameters, find_possible_distributions},
    sprite_types::RestrictionsOption,
};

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
    c.bench_function("find_100_distributions_with_setup_300", |b| {
        b.iter(|| {
            let params = set_parameters(4.7367, 3.0788, 300, 0, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(100), 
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
    c.bench_function("find_5000_distributions_with_setup_300x2", |b| {
        b.iter(|| {
            let params = set_parameters(9.4733, 6.1576, 300, 0, 20, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5000), 
                black_box(false), 
                &mut rng
            )
        })
    });
}


// These macros generate the necessary main function for the benchmark.
criterion_group!(benches, run_sprite_benchmark);
criterion_main!(benches);

