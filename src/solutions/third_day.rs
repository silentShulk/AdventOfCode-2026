use std::io::Error;

const SIZE: usize = 141;
const TREES: usize = 1632;

const INPUT: &str = include_str!("../../Inputs/day3.txt");

pub fn third_day_1() -> Result<String, Error> {
    let mut grid = [[false; SIZE]; SIZE];

    for (y, line) in INPUT.lines().enumerate() {
        for (x, b) in line.bytes().enumerate() {
            grid[y][x] = b == b'#';
        }
    }

    let mut count = 0;
    for s in 1..SIZE {
        for r in 0..SIZE - s {
            for c in 0..SIZE - s {
                if grid[r][c] && grid[r][c + s] && grid[r + s][c] && grid[r + s][c + s] {
                    count += 1;
                }
            }
        }
    }

    Ok(count.to_string())
}

pub fn third_day_2() -> Result<String, Error> {
    let mut grid = [[false; SIZE]; SIZE];
    let mut trees = [(0i32, 0i32); TREES];
    let mut len = 0;

    for (y, line) in INPUT.lines().enumerate() {
        for (x, b) in line.bytes().enumerate() {
            if b == b'#' {
                grid[y][x] = true;
                trees[len] = (x as i32, y as i32);
                len += 1;
            }
        }
    }

    let is_tree = |x: i32, y: i32| {
        x >= 0 && y >= 0 && (x as usize) < SIZE && (y as usize) < SIZE
            && grid[y as usize][x as usize]
    };

    let mut count = 0;
    let trees = &trees[..len];

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in &trees[i + 1..] {
            let (dx, dy) = (x2 - x1, y2 - y1);
            for (px, py) in [(-dy, dx), (dy, -dx)] {
                if is_tree(x1 + px, y1 + py) && is_tree(x2 + px, y2 + py) {
                    count += 1;
                }
            }
        }
    }

    Ok((count / 4).to_string())
}