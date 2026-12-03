use advent_of_code_2026::{Vec2i, include_file, include_input};
use std::collections::HashSet;
use std::fmt::Debug;
use std::str::FromStr;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum PlantedTreeFormation {
    GridAligned,
    Rotatable,
}

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
enum Pos {
    Tree,
    Ground,
}

impl From<char> for Pos {
    fn from(c: char) -> Self {
        match c {
            '#' => Pos::Tree,
            '.' => Pos::Ground,
            _ => unreachable!(),
        }
    }
}

struct Grid {
    trees: Vec<Vec2i>,
    tree_set: HashSet<Vec2i>,
}

impl FromStr for Grid {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut tree_vec = vec![];
        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                match Pos::from(c) {
                    Pos::Tree => {
                        let position = Vec2i::new(x as i64, y as i64);
                        tree_vec.push(position);
                    }
                    _ => {}
                }
            }
        }
        Ok(Grid {
            trees: tree_vec.clone(),
            tree_set: HashSet::from_iter(tree_vec),
        })
    }
}

impl Grid {
    fn count_squares(&self, planted_tree_formation: PlantedTreeFormation) -> usize {
        let mut count = 0;
        'outer: for i in 0..self.trees.len() {
            let p1 = self.trees[i];
            for j in (i + 1)..self.trees.len() {
                let p2 = self.trees[j];
                if p2.x > p1.x && (p2.y == p1.y || planted_tree_formation == PlantedTreeFormation::Rotatable) {
                    let delta = p2 - p1;
                    let p3 = Vec2i::new(p2.x - delta.y, p2.y + delta.x);
                    let p4 = Vec2i::new(p3.x - delta.x, p3.y - delta.y);
                    if self.tree_set.contains(&p3) && self.tree_set.contains(&p4) {
                        count += 1;
                    }
                } else if planted_tree_formation == PlantedTreeFormation::GridAligned {
                    continue 'outer;
                }
            }
        }
        count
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
    Grid::from_str(input)
        .unwrap()
        .count_squares(PlantedTreeFormation::GridAligned)
}

fn part_2(input: &str) -> usize {
    Grid::from_str(input)
        .unwrap()
        .count_squares(PlantedTreeFormation::Rotatable)
}
