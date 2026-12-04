use std::{fs, io::Error};

pub fn fourth_day_1() -> Result<String, Error> {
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