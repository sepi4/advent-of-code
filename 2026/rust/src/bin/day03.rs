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
        let mut y1 = 0;
        let mut y2 = y1 + square_size;
        while y2 < height {
            let mut x1 = 0;
            let mut x2 = x1 + square_size;
            while x2 < width {
                if lines[y1][x1] == '#' && lines[y1][x2] == '#' && lines[y2][x1] == '#' && lines[y2][x2] == '#' {
                    amount += 1;
                }
                x1 += 1;
                x2 += 1;
            }
            y1 += 1;
            y2 += 1;
        }
    }
    println!("part1: {}", amount)
}

fn part2(input: &str) {
}