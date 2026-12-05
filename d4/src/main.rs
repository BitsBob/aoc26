struct Barcode(String);

impl Barcode {
    fn deal(&self, length: usize, v: &mut [Option<char>]) -> bool {
        let v = &mut v[..length];
        v.fill(None);
        for (i, c) in self.0.chars().enumerate() {
            let slot = &mut v[i % length];
            match *slot {
                None | Some('?') => *slot = Some(c),
                Some(x) if c == '?' || c == x => {}
                Some(_) => return false,
            }
        }
        assert!(!v.contains(&None));
        true
    }

    fn min_instructions(&self) -> usize {
        let mut buf = vec![None; self.0.len()];
        (1..=self.0.len())
            .find(|&p| self.deal(p, &mut buf))
            .unwrap_or(0)
    }
}

fn main() {
    let input = std::fs::read_to_string("src/input.txt").expect("can't read src/input.txt");
    let total: usize = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| Barcode(line.to_string()).min_instructions())
        .sum();
    println!("{}", total);

    let whole = Barcode(input.lines().collect());
    println!("{}", whole.min_instructions());
}
