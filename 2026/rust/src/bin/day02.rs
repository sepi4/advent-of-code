use std::{collections::HashMap, iter, println};

fn main() {
    let input = include_str!("../../../input-02.txt").trim();
    part1(input);
    part2(input);
}

fn part1(input: &str) {
    // let input = "obbvb"; // 16
    // let input = "roygbv"; // 11
    // let input = "vbgyor"; // 30
    // let input = "vvvvvv"; // 35
    let program: Vec<char> = input.chars().collect();
    let i = count_steps(program);
    println!("part1: {}", i);
}

fn count_steps(program: Vec<char>) -> usize {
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
    return i
}


fn part2(input: &str) {
    // let input = "rybryb";
    // let input = "vrvbvg";
    // let input = "groovyyoyo";
    // let input = "roygbvroygbvroygbv";
    let program: Vec<char> = input.chars().collect();

    let mut chars_amount: HashMap<char, usize> = HashMap::new();
    for c in program {
        *chars_amount.entry(c).or_insert(0) += 1;
    }

    // r = head
    // tail reversed
    let waypoints: Vec<char> = "rvbgyo"
        .chars()
        .collect();

    let mut program_new: Vec<char> = Vec::new();
    for c in waypoints {
        if let Some(amount) = chars_amount.get(&c) {
            let x = *amount;
            let ss: Vec<char> = iter::repeat(c).take(x).collect();
            program_new.extend(ss);
        }
    }

    let i = count_steps(program_new);
    println!("part2: {}", i);
}