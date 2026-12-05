const COLORS: &str = "roygbv";

fn color(c: char) -> usize {
    COLORS
        .find(c)
        .unwrap_or_else(|| panic!("unknown color {c:?}"))
}

fn distance(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

fn part_1(program: &str) -> usize {
    let mut pos = 0;
    let mut total = 0;
    for next in program.chars().map(color) {
        total += distance(pos, next);
        pos = next;
    }
    total
}

fn part_2(program: &str) -> usize {
    let mut counts = [0; 6];
    for c in program.chars() {
        counts[color(c)] += 1;
    }

    let mut pos = 0;
    let mut total = 0;
    while let Some(next) = (0..6)
        .filter(|&c| counts[c] > 0)
        .max_by_key(|&c| distance(pos, c))
    {
        total += distance(pos, next) + 6 * (counts[next] - 1);
        counts[next] = 0;
        pos = next;
    }
    total
}

fn main() {
    let input = std::fs::read_to_string("src/input.txt").expect("can't read src/input.txt");
    let program = input.trim();
    println!("{}", part_1(program));
    println!("{}", part_2(program));
}
