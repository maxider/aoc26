use std::{hint::black_box, time::Instant};

use anyhow::anyhow;

use crate::Waypoint::{Blue, Green, Orange, Red, Violete, Yellow};

const INPUT: &str = include_str!("../inputs/day02.txt");
#[allow(dead_code)]
const EXAMPLE: &str = "obbvb";

fn main() {
    let start = Instant::now();
    let mut waypoints = Waypoints::default();
    let mut steps = 0;
    let mut instructions = black_box(INPUT)
        .trim()
        .chars()
        .map(|c| Waypoint::try_from(c).unwrap())
        .collect::<Vec<Waypoint>>();
    instructions.sort_by_key(|w| (*w == Red, w.clone()));
    instructions.reverse();
    for target in instructions {
        for w in waypoints.by_ref() {
            steps += 1;
            if w == target {
                break;
            }
        }
    }
    let elapsed = start.elapsed();
    println!("steps: {} | runtime: {elapsed:?}", black_box(steps));
}

#[derive(Default)]
struct Waypoints {
    counter: u8,
}

const WAYPOINT_COUNT: u8 = 6;
impl Iterator for Waypoints {
    type Item = Waypoint;

    fn next(&mut self) -> Option<Self::Item> {
        self.counter = (self.counter + 1) % WAYPOINT_COUNT;
        let w = Waypoint::try_from(self.counter).expect("this should never fail");
        Some(w)
    }
}

#[derive(Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violete,
}

impl TryFrom<u8> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => Red,
            1 => Orange,
            2 => Waypoint::Yellow,
            3 => Waypoint::Green,
            4 => Waypoint::Blue,
            5 => Violete,
            _ => return Err(anyhow!("value to large")),
        })
    }
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violete,
            _ => return Err(anyhow!("char({:?}) is not waypoint", value)),
        })
    }
}
