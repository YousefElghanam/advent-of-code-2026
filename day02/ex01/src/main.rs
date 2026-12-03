use std::fs::File;

#[derive(PartialEq, Eq)]
enum Cell {
    Tree,
    Ground,
}

struct Grid {
    size: usize,
    grid: Vec<Vec<Cell>>,
}

impl Grid {
    fn new(grid: &str) -> Self {
        let grid: Vec<Vec<Cell>> = grid
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| {
                        if c == '.' {
                            Cell::Ground
                        } else if c == '#' {
                            Cell::Tree
                        } else {
                            panic!("unknown cell in input file")
                        }
                    })
                    .collect()
            })
            .collect();
        Grid {
            size: grid.len(),
            grid,
        }
    }
    fn is_tree(&self, r: isize, c: isize) -> bool {
        r >= 0
            && c >= 0
            && (r as usize) < self.size
            && self.grid[r as usize][c as usize] == Cell::Tree
    }

    fn get_squares(&self) -> usize {
        let trees: Vec<(isize, isize)> = self
            .grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, cell)| **cell == Cell::Tree)
                    .map(move |(c, _)| (r as isize, c as isize))
            })
            .collect();

        let mut res = 0;
        for (i, &(r1, c1)) in trees.iter().enumerate() {
            for &(r2, c2) in &trees[i + 1..] {
                let (dr, dc) = (r2 - r1, c2 - c1);
                if dc <= 0 {
                    continue;
                }
                let (rr, rc) = (dc, -dr);
                if self.is_tree(r1 + rr, c1 + rc) && self.is_tree(r2 + rr, c2 + rc) {
                    res += 1;
                }
            }
        }
        res
    }
}

fn read_input_file() -> String {
    if std::env::args().count() != 2 {
        panic!("accepts exactly 1 argument: cargo run [INPUT_FILE]");
    }
    let file_name: String = std::env::args().nth(1).unwrap();
    println!("opening file {file_name}...");
    let file = File::open(file_name).expect("couldn't open input file. check permissions");

    std::io::read_to_string(file)
        .expect("couldn't read input file.")
        .trim()
        .to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_content = read_input_file();
    let grid = Grid::new(&file_content);
    let res = grid.get_squares();
    println!("distance: {res}");
    Ok(())
}
