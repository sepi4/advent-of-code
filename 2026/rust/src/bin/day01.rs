use std::{collections::HashMap, println };

fn main() {
    // let input = include_str!("../../../01/example-01.txt");
    let input = include_str!("../../../01/input-01.txt");
    solution(input);

}

fn solution(input: &str) {
    let mut hm:HashMap<u32, u32> = HashMap::new();

    // let nums: Vec<u32> = input.split("\n").map(|x| {
    //     x.parse().expect("error in parsing str to num")
    // }).collect();
    let nums: Vec<u32> = input
        .lines()
        .map(|x| x.parse().expect("error in parsing str to num"))
        .collect();

    // for num in nums {
    //     let a  = hm.get(&num);
    //     if a.is_some() {
    //        let b = a.unwrap();
    //        hm.insert(num, b + 1);
    //     } else {
    //        hm.insert(num, 1);
    //     }
    // }
    for num in nums {
        let x = hm.entry(num).or_insert(0);
        *x += 1;
    }


    // let mut vec: Vec<(&u32, &u32)> = hm
    // .iter()
    // .map(|x| (x.0, x.1))
    // .collect();
    let mut vec: Vec<(&u32, &u32)> = hm
        .iter()
        .collect();

    vec.sort_by_key(|x| x.1);

    // let mut i = 0;
    // let mut result: u32 = 1;
    // let vec2: Vec<&(&u32, &u32)> = vec.iter().rev().collect();
    // for x in vec2 {
    //     if i == 3 {
    //         break;
    //     }
    //     result *= x.0;

    //     i += 1;
    // }
    let result: u32 = vec
        .iter()
        .rev()
        .take(3)
        .map(|x| x.0)
        .product();
    println!("part1: {}", result);

    // let mut i = 0;
    // let mut result: u32 = 1;
    // for x in vec {
    //     if i == 3 {
    //         break;
    //     }
    //     result *= x.0;

    //     i += 1;
    // }
    let result2: u32 = vec
        .iter()
        .take(3)
        .map(|x| x.0)
        .product();
    println!("part2: {}", result2);
    
}
