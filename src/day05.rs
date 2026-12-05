use itertools::Itertools;

use std::{collections::HashSet, io};

use crate::day05::Operation::{Append, Backspace, ConvertToOct, DivideBy, MultiplyBy, ReplaceBy};

fn solution() {
    let mut input = String::new();

    println!("Your buttons: ");
    io::stdin().read_line(&mut input).unwrap();

    let available_operations: Vec<Operation> = input
        .trim()
        .split(['[', ' ', ']'])
        .filter(|s| !s.is_empty())
        .map(create_button)
        .collect();

    println!("input: {available_operations:?}");

    let final_result: i64 = part_1(&available_operations);
    println!("Part 1: result: {final_result:#?}");

    let final_result: i64 = part_2(&available_operations);
    println!("Part 2: result: {final_result:#?}");
}

#[derive(Debug)]
pub enum Operation {
    Append(String),
    MultiplyBy(i64),
    DivideBy(i64),
    ReplaceBy(String, String),
    ConvertToOct,
    Backspace,
}

fn create_button(input: &str) -> Operation {
    print!("{input}");
    if input.contains("oct") {
        return ConvertToOct;
    }
    if input.contains("bksp") {
        return Backspace;
    }
    if input.contains("/") {
        return DivideBy(input.replace("/", "").parse().expect("Expect an int64"));
    }
    if input.contains("*") {
        return MultiplyBy((input.replace("*", "").parse()).expect("Expect an int64"));
    }
    if input.contains("->") {
        let (old_char, new_char) = input.split_once("->").unwrap();
        return ReplaceBy(old_char.to_string(), new_char.to_string());
    }

    Append(input.to_string())
}

fn apply_operation(operation: &Operation, input: i64) -> i64 {
    match operation {
        Append(value) => {
            if input.to_string() == "0" {
                value.parse().unwrap()
            } else {
                (input.to_string() + value.as_str()).parse().unwrap()
            }
        }
        MultiplyBy(value) => input * value,
        DivideBy(value) => input / value,
        ReplaceBy(old_char, new_char) => input
            .to_string()
            .replace(old_char, new_char)
            .parse()
            .unwrap(),
        Backspace => input / 10,
        ConvertToOct => format!("{:o}", input).parse().unwrap(),
    }
}

fn part_1(available_operations: &[Operation]) -> i64 {
    let mut all_combinations: Vec<Vec<&Operation>> = Vec::new();

    for len in 1..=3 {
        let combinations = std::iter::repeat_n(available_operations.iter(), len)
            .multi_cartesian_product()
            .collect::<Vec<_>>();
        all_combinations.extend(combinations);
    }

    let mut set: HashSet<i64> = HashSet::new();
    for combination in all_combinations {
        let mut result = 0;
        for operation in combination {
            result = apply_operation(operation, result);
        }
        set.insert(result);
    }

    set.iter().sum()
}

fn part_2(available_operations: &[Operation]) -> i64 {
    let mut set: HashSet<i64> = HashSet::new();
    let mut stack: Vec<(i64, &Operation)> = available_operations
        .iter()
        .map(|operation| (0, operation))
        .collect();

    while let Some((input, operation)) = stack.pop() {
        let value: i64 = input;
        let new_value = apply_operation(operation, input);

        set.insert(value);

        if new_value >= 10_000 || new_value == 0 || set.contains(&new_value) {
            continue;
        }

        for operation in available_operations {
            stack.push((new_value, operation));
        }
    }

    set.iter().sum()
}
