fn main() {
    let input = std::fs::read_to_string("inputs/day11.txt").unwrap();
    let mut puzzle = parse(&input);
    (0..25).for_each(|_| {
        puzzle.step();
    });
    println!("A: {}", puzzle.stones.len());
    (25..75).for_each(|_| {
        puzzle.step();
    });
    println!("B: {}", puzzle.stones.len());
}

fn parse(input: &str) -> Puzzle {
    let stones = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    Puzzle { stones }
}

struct Puzzle {
    stones: Vec<u64>,
}

impl Puzzle {
    fn step(&mut self) {
        let mut i = 0;
        while i < self.stones.len() {
            let x = self.stones[i];
            match x {
                0 => self.stones[i] = 1,
                _ if x.to_string().len() % 2 == 0 => {
                    let x = x.to_string();
                    let (a, b) = x.split_at(x.len() / 2);
                    let a = a.parse().unwrap();
                    let b = b.parse().unwrap();
                    self.stones[i] = a;
                    self.stones.insert(i + 1, b);
                    i += 1;
                }
                _ => self.stones[i] = x * 2024,
            }
            i += 1;
        }
    }
}

#[test]
fn sample_a() {
    let mut puzzle = parse("125 17");
    puzzle.step();
    assert_eq!(puzzle.stones, &[253000, 1, 7]);
    puzzle.step();
    assert_eq!(puzzle.stones, &[253, 0, 2024, 14168]);
    puzzle.step();
    assert_eq!(puzzle.stones, &[512072, 1, 20, 24, 28676032]);
}
