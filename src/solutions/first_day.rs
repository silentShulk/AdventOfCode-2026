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