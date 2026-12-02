use advent_of_code_2026::{include_file, include_input};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Eq, PartialEq)]
struct ThingRecord {
    id: u64,
    priority: u64,
}

impl ThingRecord {
    fn new(id: u64, priority: u64) -> ThingRecord {
        ThingRecord { id, priority }
    }
}

impl Ord for ThingRecord {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl PartialOrd for ThingRecord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let input = include_input!();
    let started = std::time::Instant::now();
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
    println!("{:.2?}", started.elapsed());
}

fn input_to_sorted_thing_records(input: &str) -> Vec<ThingRecord> {
    let mut thing_records: Vec<ThingRecord> = input
        .lines()
        .fold(HashMap::new(), |mut acc, item| {
            let id = item.parse::<u64>().unwrap();
            acc.entry(id).or_insert(ThingRecord::new(id, 0)).priority += 1;
            acc
        })
        .into_values()
        .collect();
    thing_records.sort();
    thing_records
}

fn part_1(input: &str) -> u64 {
    let thing_records = input_to_sorted_thing_records(input);
    thing_records.iter().rev().take(3).map(|record| record.id).product()
}

fn part_2(input: &str) -> u64 {
    let thing_records = input_to_sorted_thing_records(input);
    thing_records.iter().take(3).map(|record| record.id).product()
}
