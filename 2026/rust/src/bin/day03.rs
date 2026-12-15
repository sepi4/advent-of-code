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

//     let input = "#####
// #####
// #####
// #####
// #####";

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

    // part1(&lines);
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
    let height = lines.len() as isize;
    let width = lines[0].len() as isize;
    for size in 1..height {
        for dx in 0..size {
            let dy = size - dx;

            let arr = [
                [dy, dx,],
                [-dx, dy,],
                [-dy, -dx,],
                [dx, -dy,],
            ];
            for sy in 0..height {
                for sx in 0..width {
                    let mut y = sy;
                    let mut x = sx;
                    let mut ok = true;
                    for [a, b] in arr {
                        y += a;
                        x += b;
                        let value = lines
                            .get(y as usize)
                            .and_then(|row| row.get(x as usize));
                        match value {
                            Some(v) => {
                                if *v != '#' {
                                    ok = false;
                                    break;
                                }
                            },
                            None => {
                                    ok = false;
                                    break;
                            },
                        }
                    }
                    if ok {
                        amount += 1;
                    }
                }
            }
        }
    }
    println!("{}", amount);
}