use std::{println};

fn main() {
    // let input = "obbvb"; // 16
    // let input = "roygbv"; // 11
    // let input = "vbgyor"; // 30
    // let input = "vvvvvv"; // 35
    

    let input = include_str!("../../../input-02.txt").trim();
    println!("{}", input);

    let program: Vec<char> = input.chars().collect();

    let waypoints: Vec<char> = "roygbv"
        .chars()
        .collect();

    let mut i = 0;
    let mut ii = 0;
    while ii < program.len() {
        i += 1;
        let current = waypoints[i % waypoints.len()];
        if program[ii] == current {
            ii += 1;
        }
    }

    println!("{}", i);
}

