mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type PointName = String;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn get_middle_point_of(&self, point: &Point) -> Point {
        Point {
            x: (self.x + point.x) / 2,
            y: (self.y + point.y) / 2,
        }
    }
}

#[derive(Debug)]
enum Instruction {
    Locate(Point),
    DistanceFrom((PointName, (i32, i32))),
    Between((PointName, PointName)),
    TwiceTheDistance((PointName, PointName)),
}

fn main() {
    let input =
        fs::read_to_string("input/day07.txt").expect("Should have been able to read the file");

    // println!("input: \n{input}");
    //
    part1(&input);
    part2(&input); //failed
}

fn write_equations(
    equations_hashmap: &mut HashMap<PointName, Vec<Instruction>>,
    point_name: &str,
    raw_instruction: &str,
) {
    let current_point_name = point_name.to_string();

    if raw_instruction.contains("from") {
        let (vector, point) = raw_instruction.split_once("from").unwrap();
        let (dx, dy) = vector.trim().split_once(",").unwrap();
        let dx: i32 = dx.parse().unwrap();
        let dy: i32 = dy.parse().unwrap();

        let point_name = point.trim().to_string();

        equations_hashmap
            .entry(current_point_name.clone())
            .or_default()
            .push(Instruction::DistanceFrom((point_name.clone(), (dx, dy))));
        equations_hashmap
            .entry(point_name.clone())
            .or_default()
            .push(Instruction::DistanceFrom((
                current_point_name.clone(),
                (-dx, -dy),
            )));
        return;
    }

    if raw_instruction.contains("between") {
        let raw_instruction = raw_instruction.replace("between", "");
        let (point1, point2) = raw_instruction.split_once("and").unwrap();

        let point_name_1 = point1.trim().to_string();
        let point_name_2 = point2.trim().to_string();

        equations_hashmap
            .entry(current_point_name.clone())
            .or_default()
            .push(Instruction::Between((
                point_name_1.clone(),
                point_name_2.clone(),
            )));
        equations_hashmap
            .entry(point_name_1.clone())
            .or_default()
            .push(Instruction::TwiceTheDistance((
                point_name_2.clone(),
                current_point_name.clone(),
            )));
        equations_hashmap
            .entry(point_name_2.clone())
            .or_default()
            .push(Instruction::TwiceTheDistance((
                point_name_1.clone(),
                current_point_name.clone(),
            )));
        return;
    }

    if raw_instruction.contains("at") {
        let (x, y): (i32, i32) = raw_instruction
            .replace("at", "")
            .trim()
            .split_once(",")
            .iter()
            .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
            .next()
            .expect("Expect coordinate");

        equations_hashmap
            .entry(current_point_name)
            .or_default()
            .push(Instruction::Locate(Point { x, y }));
        return;
    }

    panic!("Unknown instruction: {raw_instruction}");
}

fn create_instruction(raw_instruction: &str) -> Instruction {
    if raw_instruction.contains("from") {
        let (vector, point) = raw_instruction.split_once("from").unwrap();
        let (dx, dy) = vector.trim().split_once(",").unwrap();

        return Instruction::DistanceFrom((
            point.trim().to_string(),
            (dx.parse().unwrap(), dy.parse().unwrap()),
        ));
    }

    if raw_instruction.contains("between") {
        let raw_instruction = raw_instruction.replace("between", "");
        let (point1, point2) = raw_instruction.split_once("and").unwrap();

        return Instruction::Between((point1.trim().to_string(), point2.trim().to_string()));
    }

    if raw_instruction.contains("at") {
        let (x, y): (i32, i32) = raw_instruction
            .replace("at", "")
            .trim()
            .split_once(",")
            .iter()
            .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
            .next()
            .expect("Expect coordinate");

        return Instruction::Locate(Point { x, y });
    }

    panic!("Unknown instruction: {raw_instruction}");
}

fn part1(input: &str) {
    let mut localisation_point_map: HashMap<PointName, Point> = HashMap::new();
    let instructions_hashmap: HashMap<PointName, Instruction> = input
        .trim()
        .lines()
        .map(|line| {
            let (letter, raw_instruction) = line.trim().split_once("is").unwrap();
            (
                letter.trim().to_string(),
                create_instruction(raw_instruction),
            )
        })
        .collect();

    println!("HashMap: \n{instructions_hashmap:#?}");

    //bfs

    let mut path: Vec<(PointName, &Instruction)> = Vec::new();
    let mut stack: Vec<PointName> = vec![String::from("SHOVEL")];

    while let Some(point_name) = stack.pop() {
        println!("point_name: {point_name}");
        let instruction: &Instruction = instructions_hashmap.get(&point_name).unwrap();

        match instruction {
            Instruction::Locate(_) => (),
            Instruction::Between((point_name1, point_name2)) => {
                stack.push(point_name1.to_string());
                stack.push(point_name2.to_string());
            }
            Instruction::DistanceFrom((point_name, _)) => stack.push(point_name.to_string()),
            Instruction::TwiceTheDistance(_) => (),
        }

        path.push((point_name.to_string(), instruction));
    }
    println!("path: {path:#?}");

    while let Some((point_name, instruction)) = path.pop() {
        let point: Point = match instruction {
            Instruction::Locate(p) => *p,
            Instruction::Between((point_name1, point_name2)) => {
                let point_1: &Point = localisation_point_map
                    .get(point_name1)
                    .expect("This point should already be filled.");
                let point_2: &Point = localisation_point_map
                    .get(point_name2)
                    .expect("This point should already be filled.");

                point_1.get_middle_point_of(point_2)
            }
            Instruction::DistanceFrom((point_name, (dx, dy))) => {
                let point = localisation_point_map
                    .get(point_name)
                    .expect("This point should already be filled.");
                Point {
                    x: point.x + dx,
                    y: point.y + dy,
                }
            }
            Instruction::TwiceTheDistance((point_name_1, point_name_2)) => {
                let point_1 = localisation_point_map
                    .get(point_name_1)
                    .expect("This point should already be filled.");

                let point_2 = localisation_point_map
                    .get(point_name_2)
                    .expect("This point should already be filled.");

                Point {
                    x: point_1.x + 2 * (point_2.x - point_1.x),
                    y: point_1.y + 2 * (point_2.y - point_1.y),
                }
            }
        };
        localisation_point_map.insert(point_name, point);
    }

    println!("localisation_point_map: {localisation_point_map:#?}");
}
fn part2(input: &str) {
    panic!("Not resolved");

    let mut localisation_point_map: HashMap<PointName, Point> = HashMap::new();
    let mut equations_hashmap: HashMap<PointName, Vec<Instruction>> = HashMap::new();

    input.trim().lines().for_each(|line| {
        let (point_name, raw_instruction) = line.trim().split_once("is").unwrap();
        println!("point name : {point_name}, raw_instruction: {raw_instruction}");
        write_equations(
            &mut equations_hashmap,
            point_name.trim(),
            raw_instruction.trim(),
        );
    });

    println!("HashMap: \n{equations_hashmap:#?}");

    let mut path: VecDeque<(PointName, &Instruction)> = VecDeque::new();
    let mut stack: Vec<PointName> = vec![String::from("X")];
    let mut seen: HashSet<PointName> = HashSet::new();

    while let Some(point_name) = stack.pop() {
        seen.insert(point_name.to_string());
        for instruction in equations_hashmap.get(&point_name).unwrap() {
            match instruction {
                Instruction::Locate(_) => (),
                Instruction::Between((point_name1, point_name2)) => {
                    stack.push(point_name1.to_string());
                    stack.push(point_name2.to_string());
                }
                Instruction::DistanceFrom((point_name, _)) => stack.push(point_name.to_string()),
                Instruction::TwiceTheDistance((point_name1, point_name2)) => {
                    stack.push(point_name1.to_string());
                    stack.push(point_name2.to_string());
                }
            }
            path.push_back((point_name.to_string(), instruction));
        }
    }

    println!("path: {path:#?}");

    let number_locate = path
        .iter()
        .filter(|(_, instruction)| matches!(instruction, Instruction::Locate(_)))
        .count();

    // println!("number_locate: {number_locate:#?}");
    while let Some((current_point_name, instruction)) = path.pop_back() {
        let point: Point = match instruction {
            Instruction::Locate(p) => *p,
            Instruction::Between((point_name_1, point_name_2)) => {
                let point_1 = match localisation_point_map.get(point_name_1) {
                    Some(point) => point,
                    None => {
                        path.push_front((current_point_name, instruction));
                        continue;
                    }
                };

                let point_2 = match localisation_point_map.get(point_name_2) {
                    Some(point) => point,
                    None => {
                        path.push_front((current_point_name, instruction));
                        continue;
                    }
                };

                point_1.get_middle_point_of(point_2)
            }
            Instruction::DistanceFrom((point_name, (dx, dy))) => {
                let point = match localisation_point_map.get(point_name) {
                    Some(point) => point,
                    None => {
                        path.push_front((current_point_name, instruction));
                        continue;
                    }
                };

                Point {
                    x: point.x + dx,
                    y: point.y + dy,
                }
            }
            Instruction::TwiceTheDistance((point_name_1, point_name_2)) => {
                let point_1 = match localisation_point_map.get(point_name_1) {
                    Some(point) => point,
                    None => {
                        path.push_front((current_point_name, instruction));
                        continue;
                    }
                };

                let point_2 = match localisation_point_map.get(point_name_2) {
                    Some(point) => point,
                    None => {
                        path.push_front((current_point_name, instruction));
                        continue;
                    }
                };

                Point {
                    x: point_1.x + 2 * (point_2.x - point_1.x),
                    y: point_1.y + 2 * (point_2.y - point_1.y),
                }
            }
        };

        println!("Insert : {current_point_name}");
        localisation_point_map.insert(current_point_name, point);
    }

    println!("Localisation map: {localisation_point_map:#?}");
}
