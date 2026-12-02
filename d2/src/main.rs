fn distance(program: &str) -> usize {
    const COLORS: &str = "roygbv";
    let mut pos = 0;
    let mut total = 0;
    for c in program.chars() {
        let target = COLORS.find(c).expect("unknown color");
        total += (target + 5 - pos) % 6 + 1;
        pos = target;
    }
    total
}

fn part_1() {
    let line = std::fs::read_to_string("src/input.txt")
        .unwrap()
        .lines()
        .next()
        .unwrap_or_default()
        .to_string();
    println!("{}", distance(&line));
}

fn main() {
    part_1();
}
