use clap::Parser;

pub mod solutions;

use solutions::{
    first_day
};



#[derive(Parser, Debug)]
struct Args {
    #[arg(short='l', long="list", default_value_t=false)]
    list: bool,

    #[arg(short='d', long="day")]
    day: usize,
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
        match args.day {
            1_usize => println!("{:?}", first_day().map_err(|err| err.to_string()).unwrap()),
            _ => println!("Invalid day")
        }
    }
}