use std::{hint::black_box, time::Instant};

const INPUT: &str = include_str!("../inputs/day02.txt");

/// Steps for the order "red first, then descending", in one pass without sorting.
///
/// Every instruction costs a full lap, except the single increase from the
/// start (or the reds) to the highest color. We end on the lowest non-red color.
fn steps(input: &[u8]) -> usize {
    // rank of the lowest non-red color seen, 6 if there is none
    let lowest = input.iter().fold(6, |lowest, &b| {
        let value = match b {
            b'r' => 6,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!("char({:?}) is not waypoint", b as char),
        };
        lowest.min(value)
    });
    match lowest {
        // empty or only reds: every instruction is a full lap
        6 => 6 * input.len(),
        _ => 6 * (input.len() - 1) + lowest,
    }
}

fn main() {
    let start = Instant::now();
    let result = steps(INPUT.trim().as_bytes());
    let elapsed = start.elapsed();
    println!("steps: {} | runtime: {elapsed:?}", black_box(result));
}

#[cfg(test)]
mod tests {
    use super::steps;

    fn walk(input: &[u8]) -> usize {
        let mut targets: Vec<usize> = input
            .iter()
            .map(|&b| b"roygbv".iter().position(|&c| c == b).unwrap())
            .collect();
        targets.sort_by_key(|&t| (t == 0, t));
        targets.reverse();
        let (mut pos, mut count) = (0, 0);
        for t in targets {
            loop {
                pos = (pos + 1) % 6;
                count += 1;
                if pos == t {
                    break;
                }
            }
        }
        count
    }

    #[test]
    fn matches_walking() {
        // every string up to length 6
        for len in 0..=6u32 {
            for mut n in 0..6usize.pow(len) {
                let input: Vec<u8> = (0..len)
                    .map(|_| {
                        let c = b"roygbv"[n % 6];
                        n /= 6;
                        c
                    })
                    .collect();
                assert_eq!(steps(&input), walk(&input), "{input:?}");
            }
        }
    }
}
