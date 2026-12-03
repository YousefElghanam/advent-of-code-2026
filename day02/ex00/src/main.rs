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

    fn get_squares(&self) -> usize {
        let mut res = 0;
        for (r, row) in self.grid.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                match cell {
                    Cell::Tree => {
                        res += self.get_squares_at(r, c);
                    }
                    Cell::Ground => {}
                }
            }
        }
        res
    }

    fn get_squares_at(&self, r: usize, c: usize) -> usize {
        let mut res = 0;
        let (mut x, mut y) = (r, c);
        for _ in r..self.size {
            x += 1;
            y += 1;
            if x >= self.size || y >= self.size {
                break;
            }
            if self.grid[x][y] == Cell::Ground {
                continue;
            }
            if self.grid[r][y] == Cell::Tree && self.grid[x][c] == Cell::Tree {
                res += 1;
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
