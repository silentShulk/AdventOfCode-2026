use std::{collections::HashMap, fs, hash::Hash, io::Error};

pub fn first_day() -> Result<String, Error> {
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
    let last_indexes: HashMap<char, usize> = [('r', 1), ('o', 2), ('y', 3), ('g', 3), ('b', 3), ('v', 3),].into_iter().collect();
    let mut rearranged = String::new();

    for waypoint in input.trim().chars() {
        
    }

    Ok(String::new())
}