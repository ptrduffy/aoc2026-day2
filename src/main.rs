use std::{env, fs};

use day2::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    // dbg!(&args);

    let file_path = &args[1];    
    let program = fs::read_to_string(file_path)
        .expect("Failed to read file.");

    //println!("Program is at {:p}" , &program);

    println!("Part 2 result is: {}", 6 * program.len() - 5);

    let result = solve(&program);

    println!("Part 1 result is: {result}")

}
