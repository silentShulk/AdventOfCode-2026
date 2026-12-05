use std::{fs, io::Error};

pub fn fourth_day_1() -> Result<String, Error> {
    let input: Vec<String> = fs::read_to_string("Inputs/day4.txt")?
        .split_whitespace().map(|s| s.to_string()).collect();
    
    let mut instructions = 0;

    for barcode in input {
        let chars = barcode
            .chars()
            .enumerate()
            .filter(|&(_, c)| c != '?');
    
        let consecutive = chars
            .clone()
            .map(|(i, _)| i)
            .is_sorted_by(|a, b| a + 1 == *b);

        // If the chars are consecutive
        if consecutive {
            instructions += chars.count();
        // If all the chars are the same
        } else {
            let mut rest = chars.map(|(_, c)| c);
            if rest.next().is_none_or(|first| rest.all(|c| c == first)) {
                instructions += 1;
            }
        }

        
    }
    
    Ok(instructions.to_string())
}