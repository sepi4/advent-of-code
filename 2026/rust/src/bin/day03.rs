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
    part1(input);
    part2(input);
}

fn part1(input: &str) {

    let lines: Vec<Vec<char>> = input
        .lines()
        .map(|x| x.chars().collect())
        .collect();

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
    println!("part1: {}", amount)
}

fn part2(input: &str) {
}