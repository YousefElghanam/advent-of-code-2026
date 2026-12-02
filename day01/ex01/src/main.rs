use std::fs::File;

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
    let prog = std::io::read_to_string(file).expect("couldn't read input file.");

    let order = "rvbgyo";
    let mut sorted_prog: Vec<char> = prog
        .chars()
        .filter(|c| order.contains(c.to_string().as_str()))
        .collect::<Vec<char>>();
    sorted_prog.sort_by_key(|c| order.find(*c).unwrap());
    let sorted_prog: String = sorted_prog.into_iter().collect();
    println!("sorted prog: {sorted_prog}");

    let pattern = "roygbvroygbv";
    let mut robot_pos = 0;
    let mut distance = 0;
    for c in sorted_prog
        .chars()
        .filter(|c| pattern.contains(c.to_string().as_str()))
    {
        let fixed_pattern = pattern.get(robot_pos..(robot_pos + 6)).unwrap();
        let mut d = fixed_pattern
            .find(c)
            .expect("unexpected instruction in progoram");
        if d == 0 {
            d = 6;
        }
        distance += d;
        robot_pos = pattern.find(c).unwrap();
        println!("traveled: ({d}), to find color: {c}");
    }
    println!("distance: {distance}");
    Ok(())
}
