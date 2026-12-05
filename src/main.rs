use clap::Parser;

pub mod solutions;
use solutions::{
    first_day::{first_day_1, first_day_2},
    second_day::{second_day_1, second_day_2},
    third_day::{third_day_1, third_day_2},
    fourth_day::{fourth_day_1},
    fifth_day::{fifth_day_1},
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
            1_usize => {
                if args.part == 1 { first_day_1().unwrap() }
                else { first_day_2().unwrap() }
            },
            2_usize => {
                if args.part == 1 { second_day_1().unwrap() }
                else { second_day_2().unwrap() }
            },
            3_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            4_usize => {
                if args.part == 1 { fourth_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            5_usize => {
                if args.part == 1 { fifth_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            6_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            7_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            8_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            9_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            10_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            11_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            12_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            13_usize => {
                if args.part == 1 { third_day_1().unwrap() }
                else { third_day_2().unwrap() }
            },
            _ => String::from("Invalid day")
        };

        println!("{}", result)
    }
}