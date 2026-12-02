use std::cmp::Reverse;
use std::{collections::HashMap, io};

pub fn solution() {
    let mut input_robot_program = String::new();

    println!("Enter your robot program:");
    io::stdin().read_line(&mut input_robot_program).unwrap();
    let mut robot_program: Vec<char> = input_robot_program.trim().chars().collect();

    println!("Final distance: {}", get_robot_distance(&robot_program));

    let hashing_waypoint_value: HashMap<char, u16> =
        HashMap::from([('r', 6), ('v', 5), ('b', 4), ('g', 3), ('y', 2), ('o', 1)]);

    robot_program.sort_by_key(|c| Reverse(hashing_waypoint_value.get(c).unwrap()));
    println!(
        "Final longest distance: {}",
        get_robot_distance(&robot_program)
    );
}

// Better solution would be:
// Take in account each letter take a value according to index
// Then do comparaison between successive letter, to calculate distance
fn get_robot_distance(robot_program: &[char]) -> u32 {
    let waypoints: Vec<char> = String::from("roygbv").chars().collect();
    let mut i = 0;
    let mut j = 1;
    let mut counter = 0;

    loop {
        counter += 1;
        if robot_program[i] == waypoints[j] {
            i += 1;
        }

        if i == robot_program.len() {
            break;
        }

        if j == waypoints.len() - 1 {
            j = 0
        } else {
            j += 1
        }
    }
    counter
}
