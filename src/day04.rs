use std::{
    collections::HashSet,
    io::{self, Read},
};

const ANY: char = '?';

fn solution() {
    let mut input = String::new();

    println!("Print your barcodes:");
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    println!("input: {input:#?}");

    let bar_codes: Vec<Vec<char>> = input
        .split("\n")
        .map(|line| line.chars().collect())
        .collect();

    // println!("code_bars: {bar_codes:#?}");

    let result: Vec<usize> = bar_codes
        .iter()
        .filter(|barcode| !barcode.is_empty())
        .map(|barcode| {
            dbg!(barcode);
            let n = find_number_of_different_characters(barcode);
            find_longgest_possible_reaptable_pattern(barcode, n)
        })
        .collect();
    let min_instructions: usize = result.iter().sum();

    // println!("result: {result:#?}");
    println!("Part 1: Minimum number of instructions: {min_instructions}");

    let unique_barcode: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    let n = find_number_of_different_characters(&unique_barcode);
    let min_instructions = find_longgest_possible_reaptable_pattern(&unique_barcode, n);
    println!("Part 2: Minimum number of instructions: {min_instructions}");
}

fn find_number_of_different_characters(barcode: &[char]) -> usize {
    let mut chars: HashSet<char> = HashSet::new();
    for &c in barcode {
        if !chars.contains(&c) && c != ANY {
            chars.insert(c);
        }
    }
    chars.len().max(1)
}

fn find_longgest_possible_reaptable_pattern(barcode: &[char], min_size: usize) -> usize {
    let mut counter = min_size;
    let mut is_good = false;

    while !is_good {
        let mut pattern: Vec<char> = barcode[0..counter].to_vec();
        is_good = true;
        for chunk in barcode.chunks(counter).skip(1) {
            let min_len = counter.min(chunk.len());
            let match_pattern_result = valid_pattern(chunk, &pattern[..min_len]);

            if !match_pattern_result.is_equal {
                counter += 1;
                is_good = false;
                break;
            }
            pattern = match_pattern_result.pattern;
        }
    }
    counter
}

struct MatchPattern {
    is_equal: bool,
    pattern: Vec<char>,
}

fn valid_pattern(a: &[char], b: &[char]) -> MatchPattern {
    let mut new_pattern: Vec<char> = Vec::new();
    for (&c1, &c2) in a.iter().zip(b.iter()) {
        if c1 != ANY && c2 != ANY && c1 != c2 {
            return MatchPattern {
                is_equal: false,
                pattern: new_pattern,
            };
        }

        if c1 != ANY {
            new_pattern.push(c1);
            continue;
        }
        if c2 != ANY {
            new_pattern.push(c2);
            continue;
        }
        new_pattern.push(ANY);
    }
    MatchPattern {
        is_equal: true,
        pattern: new_pattern,
    }
}

//?o?v??g
