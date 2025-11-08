use disjoint::DisjointSet;
use itertools::Itertools;

fn main() {
    let input = std::fs::read_to_string("inputs/day12.txt").unwrap();
    let puzzle = parse(&input);
    println!("A: {}", puzzle.cost_a());
    println!("B: {}", puzzle.cost_b());
}

fn parse(input: &str) -> Puzzle {
    let lines = input.lines().collect_vec();
    let width = lines[0].len();
    let plots = lines.iter().flat_map(|l| l.chars()).collect();

    Puzzle { width, plots }
}

#[derive(Debug)]
struct Puzzle {
    width: usize,
    plots: Vec<char>,
}

impl Puzzle {
    fn left(&self, idx: usize) -> Option<usize> {
        if idx % self.width > 0 {
            Some(idx - 1)
        } else {
            None
        }
    }

    fn up(&self, idx: usize) -> Option<usize> {
        if idx >= self.width {
            Some(idx - self.width)
        } else {
            None
        }
    }

    fn right(&self, idx: usize) -> Option<usize> {
        if idx % self.width < self.width - 1 {
            Some(idx + 1)
        } else {
            None
        }
    }

    fn down(&self, idx: usize) -> Option<usize> {
        if idx < self.plots.len() - self.width {
            Some(idx + self.width)
        } else {
            None
        }
    }

    fn neighbors(&self, idx: usize) -> Vec<Option<usize>> {
        vec![
            self.left(idx),
            self.up(idx),
            self.right(idx),
            self.down(idx),
        ]
    }

    fn disjoint_set(&self) -> DisjointSet {
        let mut dj = DisjointSet::with_len(self.plots.len());
        for i in 0..self.plots.len() {
            if let Some(l) = self.left(i) {
                if self.plots[l] == self.plots[i] {
                    dj.join(l, i);
                }
            }
            if let Some(u) = self.up(i) {
                if self.plots[u] == self.plots[i] {
                    dj.join(u, i);
                }
            }
        }

        dj
    }

    fn permiter(&self, region: &[usize]) -> usize {
        let mut p = 0;
        for i in region {
            for j in self.neighbors(*i) {
                if j.map_or(true, |j| self.plots[*i] != self.plots[j]) {
                    p += 1;
                }
            }
        }
        p
    }

    fn area(&self, region: &[usize]) -> usize {
        region.len()
    }

    fn sides(&self, region: &[usize]) -> usize {
        0
    }

    fn cost_a(&self) -> usize {
        let regions = self.disjoint_set().sets();
        regions
            .iter()
            .map(|r| self.permiter(r) * self.area(r))
            .sum()
    }

    fn cost_b(&self) -> usize {
        let regions = self.disjoint_set().sets();
        regions.iter().map(|r| self.sides(r) * self.area(r)).sum()
    }
}

#[test]
fn one() {
    let puzzle = parse("AAAA\nBBCD\nBBCC\nEEEC");
    assert_eq!(puzzle.cost_a(), 140);
    assert_eq!(puzzle.cost_b(), 80);
}

#[test]
fn two() {
    let puzzle = parse(
        "RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE",
    );

    assert_eq!(puzzle.cost_a(), 1930);
    assert_eq!(puzzle.cost_b(), 1206);
}
