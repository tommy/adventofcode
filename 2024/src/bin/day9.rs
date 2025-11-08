use std::{fmt::Display, iter, ops::Range};

fn main() {
    println!(
        "{}",
        solve_a(std::fs::read_to_string("inputs/day9.txt").unwrap().trim())
    )
}

fn solve_a(input: &str) -> u64 {
    let mut puzzle = parse(input);
    puzzle.frag();
    puzzle.checksum()
}

fn solve_b(input: &str) -> u64 {
    let mut puzzle = parse(input);
    println!("{puzzle}");
    puzzle.defrag();
    puzzle.checksum()
}

#[derive(Debug, Clone)]
enum Block {
    Free,
    File(u64),
}

impl Block {
    fn is_free(&self) -> bool {
        matches!(self, Block::Free)
    }
}

#[derive(Debug, Default)]
struct Puzzle {
    blocks: Vec<Block>,
}

fn parse(input: &str) -> Puzzle {
    let mut id = 0;
    let mut chars = input.chars();
    let mut blocks = Vec::new();
    while let Some(c) = chars.next() {
        let size = c.to_string().parse().unwrap();
        blocks.extend(iter::repeat(Block::File(id)).take(size));
        if let Some(c) = chars.next() {
            let size = c.to_string().parse().unwrap();
            blocks.extend(iter::repeat(Block::Free).take(size));
        }
        id += 1;
    }

    Puzzle { blocks }
}

impl Puzzle {
    fn frag(&mut self) {
        let mut left = 0;
        let mut right = self.blocks.len() - 1;
        while left < right {
            if !self.blocks[left].is_free() {
                left += 1;
            } else if self.blocks[right].is_free() {
                right -= 1;
            } else {
                // println!("({left}, {right}): {self}");
                self.blocks.swap(left, right);
                left += 1;
                right -= 1;
            }
        }
    }

    fn defrag(&mut self) {
        dbg!(self.first_free(2));
    }

    fn first_free(&self, len: usize) -> Option<Range<usize>> {
        let mut start = 0;
        for i in 0..self.blocks.len() {
            if self.blocks[i].is_free() {
                if i - start >= len {
                    return Some(start..i + 1);
                }
            } else {
                start = i + 1;
            }
        }
        None
    }

    fn checksum(&self) -> u64 {
        self.blocks
            .iter()
            .enumerate()
            .map(|(i, b)| match b {
                Block::Free => 0,
                Block::File(id) => i as u64 * id,
            })
            .sum()
    }
}

#[test]
fn sample_a() {
    let input = r"2333133121414131402";
    let mut puzzle = parse(input);
    puzzle.frag();
    assert_eq!(puzzle.checksum(), 1928);
}

#[test]
fn sample_b() {
    let input = r"2333133121414131402";
    assert_eq!(solve_b(input), 2858);
}

impl Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Block::Free => write!(f, "."),
            Block::File(id) => write!(f, "{id}"),
        }
    }
}

impl Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for block in &self.blocks {
            write!(f, "{}", block)?;
        }
        Ok(())
    }
}
