use std::cmp::Reverse;
use std::collections::HashMap;
use std::io;

#[derive(Debug)]
struct ContainerIdOccurence {
    container_id: u64,
    count: u64,
}

pub fn solution() {
    const TOP_K: usize = 3;
    let mut counter: HashMap<u64, u64> = HashMap::new();

    println!("Enter your input:");
    loop {
        let mut input_line = String::new();

        io::stdin().read_line(&mut input_line).unwrap();

        if input_line.trim().is_empty() {
            break;
        }

        let container_id: u64 = input_line.trim().parse().expect("Expect a number.");
        let count = counter.entry(container_id).or_default();
        *count += 1
    }

    let mut sorted_counter: Vec<ContainerIdOccurence> = counter
        .iter()
        .map(|(&container_id, &count)| ContainerIdOccurence {
            container_id,
            count,
        })
        .collect();

    // println!("counter: {counter:#?}");
    // println!("sorted_counter: {sorted_counter:#?}");
    //
    if sorted_counter.is_empty() {
        panic!("Input shouldn't be empty;")
    }

    sorted_counter.sort_by_key(|item| Reverse(item.count));
    println!("Most Common Key: {}", retrieve_key(&sorted_counter, TOP_K));

    sorted_counter.sort_by_key(|item| item.count);
    println!("Least Common Key: {}", retrieve_key(&sorted_counter, TOP_K));
}

fn retrieve_key(input: &[ContainerIdOccurence], top_k: usize) -> u64 {
    input
        .iter()
        .take(top_k)
        .map(|item| item.container_id)
        .product()

    // first implementation
    // let mut key = 1;
    // for (i, container_id_occurence) in input.iter().enumerate() {
    //     key *= container_id_occurence.container_id;
    //     // dbg!(container_id_occurence);
    //     // dbg!(key);
    //     if i >= top_k - 1 {
    //         break;
    //     }
    // }
    // key
}
