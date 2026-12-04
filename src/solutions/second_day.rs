use std::{fs, io::Error};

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