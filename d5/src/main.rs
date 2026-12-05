use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(&'static str, &'static str),
    Oct,
    Bksp,
}

use Button::*;
const BUTTONS: [Button; 9] = [
    Div(3),
    Mul(5),
    Mul(8),
    Bksp,
    Append(9),
    Replace("1", "9"),
    Append(2),
    Oct,
    Replace("0", "3"),
];

fn press(b: Button, v: u64) -> u64 {
    match b {
        Append(a) => format!("{v}{a}").parse().unwrap(),
        Mul(a) => v * a,
        Div(a) => v / a,
        Replace(from, to) => v.to_string().replace(from, to).parse().unwrap(),
        Oct => format!("{v:o}").parse().unwrap(),
        Bksp => v / 10,
    }
}

fn part_1(buttons: &[Button]) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |&b| press(b, v)))
            .collect();
        seen.extend(&frontier);
    }

    seen.iter().sum()
}
fn main() {
    println!("{}", part_1(&BUTTONS));
}
