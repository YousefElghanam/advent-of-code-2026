use std::{collections::HashMap, fs::File, hash::Hash};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().count() != 2 {
        eprintln!("accepts exactly 1 argument: cargo run [INPUT_FILE]");
    }
    let file_name: String = std::env::args()
        .enumerate()
        .filter(|(i, _)| *i == 1)
        .map(|(_, file)| file)
        .collect();
    println!("opening file {file_name}...");
    let file = File::open(file_name).expect("couldn't open input file. check permissions");
    let file_as_str = std::io::read_to_string(file).expect("couldn't read input file.");
    let nums: Vec<i64> = file_as_str
        .split("\n")
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
        .collect();
    if nums.len() < 3 {
        panic!("not enough numbers found. at least 3 needed");
    }
    let mut repetition_map: HashMap<i64, usize> = HashMap::new();
    for num in nums {
        repetition_map
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut sorted: Vec<_> = repetition_map.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    let res: i64 = sorted
        .drain(0..3)
        .map(|(id, count)| {
            println!("id: {id} count: {count}");
            id
        })
        .product();
    println!("res is: {res}");
    Ok(())
}
