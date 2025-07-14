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
    // c.bench_function("find_5000_distributions_with_setup_300x2", |b| {
    //     b.iter(|| {
    //         let params = set_parameters(9.4733, 6.1576, 300, 0, 20, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
    //
    //         let mut rng = StdRng::seed_from_u64(42);
    //
    //         find_possible_distributions(
    //             black_box(&params), 
    //             black_box(5000), 
    //             black_box(false), 
    //             &mut rng
    //         )
    //     })
    // });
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


//     let big_list = [
// 56.0,19.0,32.0,84.0,41.0,95.0,39.0,84.0,84.0,93.0,74.0, 100.0,58.0,14.0,86.0,43.0,32.0,19.0,77.0,12.0, 8.0,92.0,75.0,67.0,39.0,17.0,49.0, 8.0,92.0,24.0,23.0,43.0,91.0,38.0,53.0,41.0,53.0,16.0,13.0,47.0, 9.0, 3.0,99.0,58.0,98.0,25.0,40.0,46.0,92.0,80.0,73.0,89.0,56.0,82.0,43.0,80.0,
//         37.0,25.0,44.0,31.0,88.0,92.0,48.0,35.0,30.0,13.0,77.0,69.0,85.0,39.0,18.0,79.0,28.0,40.0,22.0,27.0,91.0,30.0,17.0,13.0,71.0,95.0,94.0, 100.0, 4.0,89.0,65.0,42.0,25.0,56.0,28.0,40.0,72.0,11.0,23.0,40.0,15.0,19.0,17.0,58.0,30.0,50.0,75.0,65.0,95.0,71.0,49.0,45.0,11.0, 100.0,18.0,
// 15.0,35.0,81.0, 8.0,40.0,95.0, 100.0,95.0,66.0,27.0,38.0,32.0,67.0,96.0,58.0,21.0,30.0,46.0,27.0,39.0,43.0, 5.0,89.0,50.0,38.0,15.0,27.0,41.0,65.0,
//         90.0,98.0,20.0, 3.0,74.0,70.0,60.0,14.0,71.0,10.0,85.0,54.0,18.0,71.0,21.0,47.0,71.0,32.0,28.0,93.0,64.0, 4.0,68.0,85.0,73.0,64.0,69.0,69.0,
//         61.0,82.0,98.0,40.0,96.0,71.0,71.0,24.0,16.0, 4.0,33.0,55.0,13.0, 6.0, 7.0,41.0,20.0,46.0, 9.0, 4.0,87.0,33.0,12.0,83.0,78.0,36.0, 100.0,19.0,
//         67.0,53.0,75.0,55.0, 4.0,54.0,42.0,94.0,38.0,50.0,48.0,76.0,36.0,62.0,18.0,78.0,88.0,19.0,96.0,74.0, 100.0,26.0, 7.0,31.0,16.0,29.0,82.0,63.0,
//         49.0,38.0,52.0,34.0,46.0,27.0,27.0,40.0,15.0,56.0, 1.0,24.0,86.0,19.0,12.0,33.0,55.0,23.0,19.0,95.0,85.0, 5.0,14.0,81.0,38.0,57.0,42.0,52.0,
//         40.0,83.0,25.0, 9.0,16.0,81.0,12.0,56.0, 5.0,38.0,75.0,11.0, 3.0,70.0,98.0,95.0,37.0, 4.0,39.0,38.0,74.0,29.0,91.0,38.0,75.0,21.0,38.0,31.0,
//         94.0,74.0,71.0,37.0,28.0,97.0, 100.0,68.0,20.0,47.0,20.0,45.0,10.0,69.0,20.0,25.0,71.0,92.0, 2.0,53.0,43.0,54.0, 1.0,73.0,64.0,60.0,77.0,36.0,
//         39.0,31.0,38.0,16.0,35.0,79.0,31.0,32.0, 8.0,39.0,22.0,95.0,11.0,38.0,30.0,43.0,42.0,83.0,59.0,77.0,34.0,16.0,38.0, 7.0,80.0,11.0, 6.0,12.0,
//         89.0,54.0,68.0, 5.0,60.0, 100.0,61.0,38.0,56.0,98.0,50.0,35.0,88.0,16.0, 100.0,22.0,68.0,10.0,33.0,58.0,48.0,42.0,92.0,21.0,31.0, 1.0,85.0,50.0,
//         80.0,30.0,21.0,11.0,38.0, 1.0,45.0,73.0,36.0,40.0, 2.0, 3.0,37.0,15.0,50.0,52.0,93.0,76.0,73.0,86.0,46.0,46.0,85.0,28.0,28.0,42.0, 3.0,64.0,
//         1.0,78.0,46.0,65.0,49.0,94.0,82.0,94.0,99.0,57.0, 5.0,81.0,34.0, 8.0,80.0,33.0,25.0,59.0,32.0,77.0,82.0,57.0,15.0,85.0,20.0, 6.0,38.0,48.0,
//         18.0,95.0,64.0,62.0,67.0,21.0,96.0,10.0,66.0,51.0,41.0,27.0, 8.0,52.0,86.0,56.0,64.0,65.0,55.0, 1.0,56.0,62.0,98.0,91.0,80.0,66.0,94.0,75.0,
//         41.0,19.0, 8.0, 9.0,48.0,95.0,58.0,42.0,73.0,71.0,43.0,61.0,79.0,79.0,62.0,74.0,43.0,83.0,67.0, 3.0,95.0, 2.0, 2.0,54.0,44.0,12.0,72.0,71.0,
//         15.0,69.0,76.0,12.0,93.0,93.0,38.0,44.0,88.0,22.0, 9.0,60.0,39.0,90.0,70.0,61.0,29.0,14.0,37.0,88.0,93.0,90.0,43.0,99.0,25.0,72.0,95.0,92.0,
//         90.0,61.0,80.0,57.0,12.0,95.0, 3.0,47.0,58.0, 1.0,19.0,26.0,33.0,20.0,36.0,35.0,45.0,37.0,54.0,60.0,20.0,93.0,95.0,35.0,88.0,20.0, 4.0, 7.0,
//         16.0,98.0,98.0, 4.0,24.0,73.0,18.0,16.0,88.0,13.0,86.0,25.0,45.0,82.0,83.0,82.0,89.0,29.0,86.0,29.0,79.0,55.0,77.0,98.0,54.0,80.0,13.0,75.0,
//         67.0,93.0,54.0,52.0,79.0,90.0,88.0,38.0,36.0,72.0,79.0,60.0,87.0,88.0,76.0,88.0,93.0,55.0,97.0,96.0,17.0,46.0,78.0,61.0,59.0,48.0, 9.0,47.0,
//         39.0,92.0,20.0,60.0,36.0,82.0,62.0,68.0,34.0,52.0,49.0,55.0,35.0,48.0, 7.0,20.0,86.0,34.0,78.0,37.0,23.0, 5.0,17.0,41.0,67.0,85.0,24.0,46.0, 
//         2.0,84.0,18.0,50.0,65.0,27.0,94.0,80.0,16.0, 7.0,90.0,78.0,15.0,15.0,72.0,57.0, 6.0,35.0, 4.0, 6.0,51.0,45.0,37.0,28.0,76.0,50.0,26.0,35.0,
//         11.0,61.0, 8.0,27.0,36.0,43.0,71.0,85.0,80.0,33.0,53.0,90.0,26.0,36.0,13.0,46.0,29.0,69.0,34.0,38.0, 4.0,36.0,87.0, 4.0,43.0, 1.0,47.0,34.0,
//         62.0,95.0,46.0,47.0,35.0,18.0,12.0,83.0,86.0, 5.0,29.0, 5.0,77.0,22.0,59.0, 3.0, 7.0,43.0,33.0,33.0,28.0,89.0,46.0,87.0,87.0,84.0,84.0,18.0,
//         87.0,73.0, 7.0,40.0,89.0,42.0,87.0,43.0, 6.0,41.0,39.0,30.0,75.0,29.0,64.0,20.0,10.0,47.0, 8.0,84.0, 6.0,35.0,33.0,75.0,57.0,57.0,50.0,79.0,
//         81.0,60.0,51.0,24.0,64.0,44.0,90.0,35.0, 3.0,41.0,36.0, 4.0,14.0,49.0,32.0,71.0, 8.0, 9.0,17.0, 4.0,29.0,99.0,52.0,41.0,47.0,18.0,74.0,83.0,
//         78.0,40.0,44.0,26.0,40.0,13.0,96.0,98.0,34.0,60.0,90.0, 3.0,29.0,40.0,92.0,74.0,17.0, 6.0,24.0,11.0,16.0,44.0,78.0,20.0,98.0,53.0,73.0,37.0, 
//         41.0, 14.0, 69.0, 28.0, 20.0,  1.0, 81.0, 83.0, 88.0, 45.0, 60.0, 72.0, 46.0, 30.0, 36.0, 58.0, 97.0, 67.0,  3.0, 100.0, 91.0, 24.0, 94.0, 86.0, 51.0, 83.0, 26.0, 72.0, 
//         66.0, 15.0, 77.0, 33.0, 66.0, 89.0, 23.0,  7.0, 70.0, 59.0, 68.0, 13.0, 100.0, 77.0, 41.0, 17.0,  3.0, 99.0, 12.0, 44.0, 10.0, 33.0, 57.0, 88.0, 84.0, 34.0, 86.0, 21.0, 
//         79.0, 42.0,  7.0,  4.0,  1.0, 49.0, 98.0, 67.0, 47.0, 87.0, 93.0, 64.0, 46.0, 96.0, 20.0, 55.0, 60.0, 99.0, 52.0, 29.0, 47.0, 77.0, 70.0, 68.0, 95.0, 12.0, 78.0, 78.0, 
//         57.0, 80.0, 26.0, 16.0, 77.0, 64.0, 58.0, 47.0, 98.0, 63.0, 52.0,  9.0, 70.0, 66.0, 33.0, 79.0, 29.0, 15.0, 16.0,  7.0, 52.0, 48.0,  2.0, 52.0, 97.0, 37.0, 51.0, 38.0,  
//         5.0, 51.0, 83.0, 55.0, 65.0,  6.0, 26.0,  3.0, 50.0, 25.0, 39.0, 74.0, 16.0, 45.0, 38.0, 31.0,  7.0, 98.0, 96.0, 55.0, 61.0,  9.0,  8.0, 94.0, 75.0,  8.0, 50.0, 55.0, 
//         51.0, 77.0, 51.0, 81.0, 90.0, 62.0, 20.0, 67.0, 48.0, 22.0, 34.0, 64.0, 63.0, 14.0, 85.0, 19.0, 52.0,  8.0, 14.0,  1.0, 14.0, 53.0, 33.0, 57.0, 50.0, 12.0, 48.0, 63.0, 
//         12.0,  5.0, 43.0, 88.0, 34.0, 66.0, 98.0, 17.0,  3.0, 34.0, 12.0,  9.0, 77.0,  6.0, 63.0, 25.0, 31.0, 95.0, 60.0, 88.0, 68.0, 56.0,  6.0,  3.0, 99.0, 86.0, 12.0,  7.0, 
//         22.0, 64.0, 76.0, 96.0, 72.0, 96.0, 34.0, 22.0, 99.0, 89.0, 49.0, 70.0, 12.0, 48.0, 28.0, 25.0, 34.0, 47.0, 84.0,  3.0
//     ];
//     c.bench_function("find_5_distributions_with_setup_1000x100", |b| {
//         b.iter(|| {
//             let params = set_parameters(mean(&big_list), std_dev(&big_list).unwrap(), big_list.len() as u32, 1, 100, None, None, 1, None, RestrictionsOption::Default, true).unwrap();
//
//             let mut rng = StdRng::seed_from_u64(42);
//
//             find_possible_distributions(
//                 black_box(&params), 
//                 black_box(5), 
//                 black_box(false), 
//                 &mut rng
//             )
//         })
//     });
    c.bench_function("find_5_distributions_with_setup_1000x50", |b| {
        b.iter(|| {

            let params = set_parameters(26.281, 14.6339, 1000, 1, 50, Some(3), None, 1, None, RestrictionsOption::Default, true).unwrap();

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

            let params = set_parameters(50.9570, 28.7599, 1000, 1, 100, Some(4), None, 1, None, RestrictionsOption::Default, true).unwrap();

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

            let params = set_parameters(247.7416, 145.7808, 5000, 1, 500, Some(4), None, 1, None, RestrictionsOption::Default, true).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(5), 
                black_box(false), 
                &mut rng
            )
        })
    });
    c.bench_function("find_50_distributions_with_setup_5000x500", |b| {
        b.iter(|| {

            let params = set_parameters(247.7416, 145.7808, 5000, 1, 500, Some(4), None, 1, None, RestrictionsOption::Default, true).unwrap();

            let mut rng = StdRng::seed_from_u64(42);

            find_possible_distributions(
                black_box(&params), 
                black_box(50), 
                black_box(false), 
                &mut rng
            )
        })
    });
    // c.bench_function("find_500_distributions_with_setup_1000x100", |b| {
    //     b.iter(|| {
    //         let params = set_parameters(50.556457999999999, 29.150266999999999, 1231, 1, 100, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
    //         // let params = set_parameters(50.5565, 29.1503, 1231, 1, 100, None, None, 1, None, RestrictionsOption::Default, false).unwrap();
    //
    //         let mut rng = StdRng::seed_from_u64(42);
    //
    //         find_possible_distributions(
    //             black_box(&params), 
    //             black_box(500), 
    //             black_box(false), 
    //             &mut rng
    //         )
    //     })
    // });
}


// These macros generate the necessary main function for the benchmark.
criterion_group!(benches, run_sprite_benchmark);
criterion_main!(benches);

