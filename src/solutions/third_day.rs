use std::{fs, io::Error};

pub fn third_day_1() -> Result<String, Error> {
    let input = fs::read_to_string("Inputs/day3.txt")?;

    let mut row = 0;
    let mut col = 1;
    let mut current_row_len = 0;
    
    for c in input.chars() {
        if c == '\n' {
            col += 1;
            if row == 0 {
                row = current_row_len;
            }
            current_row_len = 0;
        } else {
            current_row_len += 1;
        }
    }
    if current_row_len > 0 && row == 0 {
        row = current_row_len;
    }

    let mut grid: Vec<Vec<u8>> = vec![vec![0; row as usize]; col as usize];

    let mut x = 0;
    let mut y = 0;
    for c in input.chars() {
        if c == '\n' {
            y += 1;
            x = 0;
        } else {
            grid[y as usize][x as usize] = (c == '#') as u8;
            x += 1;
        }
    }

    let mut res = 0;
    let maxs = (row.min(col) - 1) as usize;
    for s in (1..=maxs).rev() {
        for r in 0..(col as usize - s) {
            for c in 0..(row as usize - s) {
                if grid[r][c] != 0 
                    && grid[r][c + s] != 0 
                    && grid[r + s][c] != 0 
                    && grid[r + s][c + s] != 0 {
                    res += 1;
                }
            }
        }
    }

    Ok(res.to_string())
}