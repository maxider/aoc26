use std::{hint::black_box, time::Instant};

const INPUT: &str = include_str!("../inputs/day02.txt");
const COLORS: &str = "roygbv";

fn to_number(c: char) -> usize {
    COLORS.find(c).expect("char is not a waypoint")
}

/// Every full lap costs 6 steps, plus the position we end on.
fn steps(targets: &[usize]) -> usize {
    let (wraps, last) = targets
        .iter()
        .fold((0, 0), |(wraps, prev), &t| (wraps + usize::from(t <= prev), t));
    COLORS.len() * wraps + last
}

fn main() {
    let start = Instant::now();
    let mut targets: Vec<usize> = black_box(INPUT).trim().chars().map(to_number).collect();
    // Same order as day02: Red (0) first, then descending
    targets.sort_by_key(|&t| (t == 0, t));
    targets.reverse();
    let result = steps(&targets);
    let elapsed = start.elapsed();
    println!("steps: {} | runtime: {elapsed:?}", black_box(result));
}
