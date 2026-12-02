use std::collections::HashMap;
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
    path::Path,
};

fn read_lines(path: impl AsRef<Path>) -> io::Result<Vec<i32>> {
    let mut numbers = Vec::new();
    for line in BufReader::new(File::open(path)?).lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        numbers.push(line.parse().expect("Invalid integer"));
    }
    Ok(numbers)
}

fn mode(numbers: &[i32]) -> Option<i32> {
    let mut counts = HashMap::new();
    for &num in numbers {
        *counts.entry(num).or_insert(0) += 1;
    }

    counts
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(value, _)| value)
}

fn least_frequent(numbers: &[i32]) -> Option<i32> {
    let mut counts = HashMap::new();
    for &num in numbers {
        *counts.entry(num).or_insert(0usize) += 1;
    }

    counts
        .into_iter()
        .min_by_key(|&(_, count)| count)
        .map(|(value, _)| value)
}

fn part_1() {
    let mut data = read_lines("src/input.txt").unwrap();
    let mut sln = 1;

    for _ in 0..3 {
        let mode = mode(&data).unwrap();
        sln *= mode;
        println!("{}", mode);
        data.retain(|&item| item != mode);
    }

    println!("{}\n", sln);
}

fn part_2() {
    let mut data = read_lines("src/input.txt").unwrap();
    let mut sln = 1;

    for _ in 0..3 {
        let min = least_frequent(&data).unwrap();
        sln *= min;
        println!("{}", min);
        data.retain(|&item| item != min);
    }

    println!("{}\n", sln);
}
fn main() {
    part_1();
    part_2();
}
