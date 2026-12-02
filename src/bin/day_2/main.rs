use advent_of_code_2026::{include_file, include_input};
use std::collections::HashMap;
use std::fmt::Debug;
use std::str::FromStr;

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
enum WayPoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for WayPoint {
    fn from(c: char) -> Self {
        match c {
            'r' => WayPoint::Red,
            'o' => WayPoint::Orange,
            'y' => WayPoint::Yellow,
            'g' => WayPoint::Green,
            'b' => WayPoint::Blue,
            'v' => WayPoint::Violet,
            _ => unreachable!(),
        }
    }
}

struct ProgramInstructions(Vec<WayPoint>);

impl FromStr for ProgramInstructions {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(ProgramInstructions(
            s.chars().map(WayPoint::from).collect::<Vec<WayPoint>>(),
        ))
    }
}

struct Program {
    waypoints: Vec<WayPoint>,
    waypoints_map: HashMap<WayPoint, usize>,
    instructions: ProgramInstructions,
}

impl Program {
    fn new(waypoints: Vec<WayPoint>, instructions: ProgramInstructions) -> Program {
        Program {
            waypoints_map: waypoints
                .iter()
                .enumerate()
                .map(|(index, waypoint)| (*waypoint, index))
                .collect(),
            waypoints,
            instructions,
        }
    }

    fn run(&self) -> usize {
        let mut current_position = 0usize;
        let mut total_distance_traveled = 0usize;
        for waypoint in self.instructions.0.iter() {
            let next_position = *self
                .waypoints_map
                .get(waypoint)
                .unwrap_or_else(|| panic!("Failed to get waypoint '{:?}'", waypoint));
            let diff = next_position as isize - current_position as isize;
            total_distance_traveled += if diff <= 0 {
                self.waypoints.len() as isize + diff
            } else {
                diff
            } as usize;
            current_position = next_position;
        }
        total_distance_traveled
    }

    fn by_max_distance(&self) -> Program {
        let mut instructions = self.instructions.0.clone();
        let first = vec![self.waypoints[0]];
        let rest = self.waypoints[1..].iter().rev().collect::<Vec<_>>();
        let waypoints_ordering = first.iter().chain(rest).collect::<Vec<&WayPoint>>();
        let waypoints_map = waypoints_ordering
            .iter()
            .enumerate()
            .map(|(index, waypoint)| (*waypoint, index))
            .collect::<HashMap<_, _>>();
        instructions.sort_by(|a, b| {
            waypoints_map
                .get(a)
                .unwrap_or_else(|| panic!("Failed to get waypoint '{:?}'", a))
                .cmp(
                    &waypoints_map
                        .get(b)
                        .unwrap_or_else(|| panic!("Failed to get waypoint '{:?}'", b)),
                )
        });
        Program::new(self.waypoints.clone(), ProgramInstructions(instructions))
    }
}

fn main() {
    let input = include_input!();
    let started = std::time::Instant::now();
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
    println!("{:.2?}", started.elapsed());
}

fn part_1(input: &str) -> usize {
    let waypoints = vec![
        WayPoint::Red,
        WayPoint::Orange,
        WayPoint::Yellow,
        WayPoint::Green,
        WayPoint::Blue,
        WayPoint::Violet,
    ];
    let program = Program::new(
        waypoints,
        ProgramInstructions::from_str(input)
            .unwrap_or_else(|_| panic!("Failed to parse input '{}'", input)),
    );
    program.run()
}

fn part_2(input: &str) -> usize {
    let waypoints = vec![
        WayPoint::Red,
        WayPoint::Orange,
        WayPoint::Yellow,
        WayPoint::Green,
        WayPoint::Blue,
        WayPoint::Violet,
    ];
    let program = Program::new(
        waypoints,
        ProgramInstructions::from_str(input)
            .unwrap_or_else(|_| panic!("Failed to parse input '{}'", input)),
    )
    .by_max_distance();
    program.run()
}
