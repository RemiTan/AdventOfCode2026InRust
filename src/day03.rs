use std::io;

const TREE: char = '#';

pub fn solution() {
    let mut raw_map: Vec<String> = Vec::new();

    println!("Enter your map:");

    loop {
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();

        if line.trim().is_empty() {
            break;
        }

        raw_map.push(line.trim().to_string());
    }

    let map: Vec<Vec<char>> = raw_map.iter().map(|line| line.chars().collect()).collect();

    if map.is_empty() {
        return;
    }

    let height = map.len();
    let width = map[0].len();

    let mut rotated_square_count = 0;
    let mut axis_aligned_square = 0;

    for i in 0..height {
        for j in 0..width {
            if map[i][j] != TREE {
                continue;
            }

            // 1. Axis-aligned squares
            axis_aligned_square +=
                count_axis_aligned_square_from_position(&map, i, j, height, width);

            // 2. Rotated squares (any angle)
            rotated_square_count += count_rotated_square_from_position(
                &map,
                i as isize,
                j as isize,
                height as isize,
                width as isize,
            );
        }
    }
    println!("Part 1: Axis aligned squares: {axis_aligned_square}");
    println!("Part 2: Rotated squares: {rotated_square_count}");
}

fn count_axis_aligned_square_from_position(
    map: &[Vec<char>],
    i: usize,
    j: usize,
    height: usize,
    width: usize,
) -> u32 {
    let mut counter = 0;

    for k in 1..=(height - 1 - i).min(width - 1 - j) {
        if map[i + k][j] == TREE && map[i][j + k] == TREE && map[i + k][j + k] == TREE {
            counter += 1;
        }
    }
    counter
}

fn count_rotated_square_from_position(
    map: &[Vec<char>],
    i: isize,
    j: isize,
    height: isize,
    width: isize,
) -> u32 {
    let mut counter = 0;

    for dr in 1..height {
        for dc in -(width - 1)..width {
            let r1 = i;
            let c1 = j;

            let r2 = i + dr;
            let c2 = j + dc;

            let r3 = i - dc;
            let c3 = j + dr;

            let r4 = i + dr - dc;
            let c4 = j + dr + dc;

            let points = [(r1, c1), (r2, c2), (r3, c3), (r4, c4)];

            let top_left = points.iter().min().unwrap();

            if *top_left != (r1, c1) {
                continue;
            }

            if points.iter().all(|&(row, col)| {
                row >= 0
                    && row < height
                    && col >= 0
                    && col < width
                    && map[row as usize][col as usize] == TREE
            }) {
                counter += 1;
            }
        }
    }
    counter
}
