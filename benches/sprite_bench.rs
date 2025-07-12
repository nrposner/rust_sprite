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
            let params = set_parameters(4.77, 3.2031, 100, 1, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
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
            let params = set_parameters(4.77, 3.2031, 100, 1, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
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
            let params = set_parameters(4.7367, 3.0788, 300, 1, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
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
            let params = set_parameters(4.7367, 3.0788, 300, 1, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
            
            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(30), 
                black_box(false), 
                &mut rng
            )
        })
    });
}


// These macros generate the necessary main function for the benchmark.
criterion_group!(benches, run_sprite_benchmark);
criterion_main!(benches);

// fn bench_1() {
//     // 2. Define the benchmark.
//     Criterion::bench_function(&mut Criterion::default(), "find_5_distributions", |b| {
//
//         // `b.iter` runs the code inside its closure multiple times 
//         // to get a reliable performance measurement.
//         b.iter(|| {
//
//             let sprite_parameters = set_parameters(4.77, 3.2031, 100, 1, 10, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
//
//
//             // Use a seeded RNG for consistent benchmark runs.
//             let mut rng = StdRng::seed_from_u64(42);
//
//
//             // `black_box` is a hint to the compiler to not optimize away
//             // the function call or its arguments, ensuring a realistic benchmark.
//             find_possible_distributions(
//                 black_box(&sprite_parameters), 
//                 black_box(5), 
//                 black_box(false), 
//                 &mut rng
//             )
//         })
//     });
//     // let results = find_possible_distributions(&sprite_parameters, 5, false, &mut StdRng::seed_from_u64(1234));
// }
//
// criterion_group!(benches, bench_1);
// criterion_main!(benches);
//
