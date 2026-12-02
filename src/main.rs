use clap::Parser;

pub mod solutions;

use solutions::{
    first_day,
    second_day_1, second_day_2
};



#[derive(Parser, Debug)]
struct Args {
    #[arg(short='l', long="list", default_value_t=false)]
    list: bool,

    #[arg(short='d', long="day")]
    day: usize,

    #[arg(short='p', long="part", default_value_t=1)]
    part: usize
}

#[derive(Debug)]
struct Problem {
    text: String,
    solution: String
}


fn main() {
    let args = Args::parse();
    let problems: &[Problem] = &[];

    if args.list {
        for p in problems {
            println!("{:?}", p.text);
            println!("{:?}\n", p.solution)
        }
    }
    else {
        let result = match args.day {
            1_usize => first_day().unwrap(),
            2_usize => {
                if args.part == 1 { second_day_1().unwrap() }
                else { second_day_2().unwrap() }
            },
            _ => String::from("Invalid day")
        };

        println!("{}", result)
    }
}