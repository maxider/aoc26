use std::collections::HashMap;

fn main() {
    const INPUT: &str = include_str!("../inputs/day01.txt");
    let counts = INPUT
        .lines()
        .map(|l| l.parse().expect("failed to parse line"))
        .fold(HashMap::<u32, u32>::new(), |mut prev, l| {
            *prev.entry(l).or_insert(0) += 1;
            prev
        });

    let mut pairs: Vec<(u32, u32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    // pairs.reverse();
    let mut prod = 1;
    for e in pairs[0..3].iter() {
        prod *= e.0;
    }
    println!("prod: {prod}")
}
