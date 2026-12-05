use std::{collections::HashSet, io::Error};

#[derive(Copy, Clone)]
enum Operation {
    ZeroToTwo,
    Backspace,
    Insert4,
    ToOctal,
    OneToNine,
    DivideByTwo,
    TimesEight,
    TimesFive,
    Insert9,
}

pub fn fifth_day_1() -> Result<String, Error> {
    let mut combinations = [[Operation::Backspace; 3]; 729];
    get_dispositions_with_repetition(
        &[
            Operation::ZeroToTwo,
            Operation::Backspace,
            Operation::Insert4,
            Operation::ToOctal,
            Operation::OneToNine,
            Operation::DivideByTwo,
            Operation::TimesEight,
            Operation::TimesFive,
            Operation::Insert9,
        ],
        &mut combinations,
    );

    let mut seen = HashSet::from([0]);
    let mut current = String::from('0');
    for c in combinations {
        for op in c {
            match op {
                Operation::ZeroToTwo => current = String::from_iter(current.chars().map(|c| if c == '0' { '2' } else { c })),
                Operation::Backspace => {
                    if current.len() == 1 { current = String::from('0') }
                    else { _ = current.pop() }
                },
                Operation::Insert4 => {
                    if current.len() == 1 && current.chars().nth(0).unwrap() == '0' {
                        current = String::from('4');
                    } else {
                        current.push('4');
                    }
                },
                Operation::ToOctal => {
                    let current_number = current.parse::<i32>().unwrap();
                    current = format!("{current_number:o}")
                },
                Operation::OneToNine => current = String::from_iter(current.chars().map(|c| if c == '1' { '9' } else { c })),
                Operation::DivideByTwo => current = ((current.parse::<i32>().unwrap())/2).to_string(),
                Operation::TimesEight => current = ((current.parse::<i32>().unwrap())*8).to_string(),
                Operation::TimesFive => current = ((current.parse::<i32>().unwrap())*5).to_string(),
                Operation::Insert9 => {
                    if current.len() == 1 && current.chars().nth(0).unwrap() == '0' {
                        current = String::from('9');
                    } else {
                        current.push('9');
                    }
                },   
            }
            
            seen.insert(current.parse::<i32>().unwrap());
        }

        current = String::from('0');
    }

    Ok(seen.iter().sum::<i32>().to_string())
}

fn get_dispositions_with_repetition(operations: &[Operation], out: &mut [[Operation; 3]; 729]) {
    let mut idx = 0;

    for &a in operations {
        for &b in operations {
            for &c in operations {
                out[idx] = [a, b, c];
                idx += 1;
            }
        }
    }
}