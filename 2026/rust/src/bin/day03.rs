fn main() {
    let input = include_str!("../../../input-03.txt").trim();
//     let input = "#.###
// .##.#
// ##.##
// .#.#.
// .##.#";

//     let input = "#.#.#
// .....
// #.#.#
// .....
// #.#.#";

    let input = "#####
#####
#####
#####
#####";

// let input = "#######
// #######
// #######
// #######
// #######
// #######
// #######";
    let lines: Vec<Vec<char>> = input
        .lines()
        .map(|x| x.chars().collect())
        .collect();

    part1(&lines);
    part2(&lines);
}

fn part1(lines: &Vec<Vec<char>>) {
    let mut amount = 0;

    // start from small square
    // go through whole input
    // make square bigger
    let height = lines.len();
    let width = lines[0].len();
    for square_size in 1..height {
        for y1 in 0..height - square_size {
            let y2 = y1 + square_size;
            for x1 in 0..width - square_size {
                let x2 = x1 + square_size;
                if lines[y1][x1] == '#' 
                    && lines[y1][x2] == '#' 
                    && lines[y2][x1] == '#' 
                    && lines[y2][x2] == '#' 
                {
                    amount += 1;
                }
            }
        }
    }
    // println!("part1: {}", amount)
}

fn part2(lines: &Vec<Vec<char>>) {
    let mut amount = 0;

    // start from small square
    // select "rotation level", how much vertical and how much horizontal
    // go through all lines
    // make square bigger
    let height = lines.len();
    let width = lines[0].len();
    for square_size in 1..height {
        println!("square_size={}", square_size);
        for dx in 0..square_size {
            let dy = square_size - dx;
            // let dx = square_size;
            println!("dy={}, dx={}", dy, dx);
        }
        println!("\n");
    }
}