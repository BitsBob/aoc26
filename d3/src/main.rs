fn read_grid(path: &str) -> Vec<Vec<u8>> {
    std::fs::read_to_string(path)
        .expect("can't read input file")
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

fn main() {
    let grid = read_grid("src/input.txt");
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'#' {
                for d in 1..(rows - r).min(cols - c) {
                    if grid[r + d][c] == b'#'
                        && grid[r][c + d] == b'#'
                        && grid[r + d][c + d] == b'#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("{}", squares);
}
