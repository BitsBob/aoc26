fn read_grid(path: &str) -> Vec<Vec<u8>> {
    std::fs::read_to_string(path)
        .expect("can't read input file")
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

fn part_1(grid: &[Vec<u8>]) -> usize {
    let (rows, cols) = (grid.len(), grid[0].len());
    let tree = |r: usize, c: usize| grid[r][c] == b'#';
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if tree(r, c) {
                for d in 1..(rows - r).min(cols - c) {
                    if tree(r + d, c) && tree(r, c + d) && tree(r + d, c + d) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn part_2(grid: &[Vec<u8>]) -> usize {
    let (rows, cols) = (grid.len(), grid[0].len());
    let tree = |r: usize, c: usize| grid[r][c] == b'#';
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            for d in 1..(rows - r).min(cols - c) {
                for t in 0..d {
                    if tree(r, c + t)
                        && tree(r + t, c + d)
                        && tree(r + d, c + d - t)
                        && tree(r + d - t, c)
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}
fn main() {
    let grid = read_grid("src/input.txt");
    println!("{}", part_1(&grid));
    println!("{}", part_2(&grid));
}
