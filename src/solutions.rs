use std::{fs, io::Error};

pub fn first_day_1() -> Result<String, Error> {
    let input = fs::read_to_string("Inputs/day1.txt")?;

    let mut counts = [0u16; 1000];
    for id in input.split_whitespace().filter_map(|i| i.parse::<usize>().ok()) {
        counts[id] += 1;
    }

    let mut top3 = [(0u16, 0u16); 3];
    let mut min_idx = 0;

    for (id, &count) in counts.iter().enumerate() {
        if count > top3[min_idx].1 {
            top3[min_idx] = (id as u16, count);

            min_idx = 0;
            if top3[1].1 < top3[min_idx].1 { min_idx = 1; }
            if top3[2].1 < top3[min_idx].1 { min_idx = 2; }
        }
    }

    let answer = (top3[0].0 as u32) * (top3[1].0 as u32) * (top3[2].0 as u32);
    Ok(answer.to_string())
}
pub fn first_day_2() -> Result<String, Error> {
    let input = fs::read_to_string("Inputs/day1.txt")?;

    let mut counts = [0u16; 1000];
    for id in input.split_whitespace().filter_map(|i| i.parse::<usize>().ok()) {
        counts[id] += 1;
    }
    
    let mut bottom3 = [(0u16, u16::MAX); 3];
    let mut max_idx = 0;

    for (id, &count) in counts.iter().enumerate() {
        if count > 0 && count < bottom3[max_idx].1 {
            bottom3[max_idx] = (id as u16, count);

            max_idx = 0;
            if bottom3[1].1 > bottom3[max_idx].1 { max_idx = 1; }
            if bottom3[2].1 > bottom3[max_idx].1 { max_idx = 2; }
        }
    }

    let answer = (bottom3[0].0 as u32) * (bottom3[1].0 as u32) * (bottom3[2].0 as u32);
    Ok(answer.to_string())
}

pub fn second_day_1() -> Result<String, Error> {
    let input = fs::read_to_string("Inputs/day2.txt")?;

    const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    
    let mut steps = 0;
    let mut current_pos = 0;

    for waypoint in input.trim().chars() {
        let target_pos = SEQUENCE.iter().position(|&p| p == waypoint).unwrap();
        
        steps += if target_pos <= current_pos {
            6 - current_pos + target_pos
        } else {
            target_pos - current_pos
        };

        current_pos = target_pos;
    }

    Ok(steps.to_string())
}
pub fn second_day_2() -> Result<String, Error> {
    let input = fs::read_to_string("Inputs/day2.txt")?;

    const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    
    let mut last_indexes = [0, 0, 0, 0, 0, 0];
    let mut rearranged = vec![];

    for waypoint in input.trim().chars() {
        match waypoint {
            'r' => {
                rearranged.insert(last_indexes[0], waypoint);
                for index in &mut last_indexes[0..] {
                    *index += 1;
                }
            }
            'v' => {
                rearranged.insert(last_indexes[1], waypoint);
                for index in &mut last_indexes[1..] {
                    *index += 1;
                }
            }
            'b' => {
                rearranged.insert(last_indexes[2], waypoint);
                for index in &mut last_indexes[2..] {
                    *index += 1;
                }
            }
            'g' => {
                rearranged.insert(last_indexes[3], waypoint);
                for index in &mut last_indexes[3..] {
                    *index += 1;
                }
            }
            'y' => {
                rearranged.insert(last_indexes[4], waypoint);
                for index in &mut last_indexes[4..] {
                    *index += 1;
                }
            }
            'o' => {
                rearranged.insert(last_indexes[5], waypoint);
                for index in &mut last_indexes[5..] {
                    *index += 1;
                }
            }
            _ => (),
        }
    }

    let mut steps = 0;
    let mut current_pos = 0;

    for waypoint in rearranged {
        let target_pos = SEQUENCE.iter().position(|&p| p == waypoint).unwrap();

        steps += if target_pos <= current_pos {
            6 - current_pos + target_pos
        } else {
            target_pos - current_pos
        };

        current_pos = target_pos;
    }

    Ok(steps.to_string())
}



pub fn third_day() -> Result<String, Error> {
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

    // Scan for squares
    let mut res = 0;
    let maxs = (row.min(col) - 1) as usize;
    for s in (1..=maxs).rev() {
        for r in 0..(col as usize - s) {  // Changed to col since we're iterating over rows
            for c in 0..(row as usize - s) {  // Changed to row since we're iterating over columns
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



pub fn fourth_day() -> Result<String, Error> {
    let input: Vec<String> = fs::read_to_string("Inputs/day4.txt")?
        .split_whitespace().map(|s| s.to_string()).collect();
    
    let mut instructions = 0;

    for barcode in input {
        if barcode.chars().filter(|c| *c != '?').count() == 1 {
            instructions += 1;
            continue;
        }
        else if barcode.chars().all(|c| c == '?') {
            instructions += 1;
            continue;
        }

        
    }
    
    Ok(instructions.to_string())
}