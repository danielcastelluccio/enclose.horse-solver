use std::{collections::{HashSet, VecDeque}, io};

#[derive(PartialEq)]
pub enum Tile {
    Water,
    Grass,
    Apple,
    Bee,
    Cherry,
    Portal,
    PlacedWall
}

#[derive(Ord, PartialOrd, PartialEq, Eq, Hash, Clone, Debug)]
pub struct Position {
    pub row: u16,
    pub col: u16
}

pub struct Portal {
    pub a: Position,
    pub b: Position
}

pub struct Input {
    pub max_walls: usize,
    pub rows: u16,
    pub cols: u16,
    pub maze: Box<[Box<[Tile]>]>,
    pub start: Position,
    pub portals: Box<[Portal]>,
    pub walls: HashSet<Position>,
}

impl Input {
    pub fn get_tile(&self, position: &Position) -> &Tile {
        return &self.maze[position.row as usize][position.col as usize];
    }
}

pub fn parse_input() -> Input {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("");
    let max_walls: usize = input.trim().parse().expect("");

    input.clear();
    io::stdin().read_line(&mut input).expect("");
    let (rows, cols) = input.trim().split_once(' ').expect("");
    let (rows, cols) = (rows.parse().expect(""), cols.parse().expect(""));

    let mut start = None;

    let mut maze = Vec::new();
    let mut walls = HashSet::new();
    for row_num in 0..rows {
        input.clear();
        io::stdin().read_line(&mut input).expect("");

        let mut row = Vec::new();
        for (col_num, c) in input.trim().chars().enumerate() {
            row.push(match c {
                '#' => Tile::Water,
                '.' => Tile::Grass,
                'p' => Tile::Portal,
                'a' => Tile::Apple,
                'b' => Tile::Bee,
                'c' => Tile::Cherry,
                'W' => {
                    walls.insert(Position { row: row_num, col: col_num as u16 });
                    Tile::Grass
                },
                'H' => {
                    start = Some(Position { row: row_num, col: col_num as u16 });
                    Tile::Grass
                },
                _ => panic!("{}", c)
            })
        }

        maze.push(row.into_boxed_slice());
    }

    input.clear();
    io::stdin().read_line(&mut input).expect("");
    let portal_count: usize = input.trim().parse().expect("");
    let mut portals = Vec::new();
    for _ in 0..portal_count {
        input.clear();
        io::stdin().read_line(&mut input).expect("");
        let positions: Box<[usize]> = input.trim().split(' ').map(|s| s.parse::<usize>().expect("")).collect();

        portals.push(Portal {
            a: Position {
                row: positions[0] as u16,
                col: positions[1] as u16,
            },
            b: Position {
                row: positions[2] as u16,
                col: positions[3] as u16,
            }
        });
    }

    Input {
        max_walls,
        rows,
        cols,
        maze: maze.into_boxed_slice(),
        start: start.unwrap(),
        portals: portals.into_boxed_slice(),
        walls
    }
}

pub fn calculate_score(input: &Input, walls: &HashSet<Position>) -> Option<isize> {
    if walls.len() > input.max_walls {
        return None;
    }

    struct QueueElement {
        position: Position,
        from_portal: bool,
    }

    fn append_if_valid(input: &Input, walls: &HashSet<Position>, q: &mut VecDeque<QueueElement>, position: Position, from_portal: bool) {
        if input.get_tile(&position) == &Tile::Water || walls.contains(&position) {
            return
        }

        q.push_back(QueueElement {
            position,
            from_portal,
        });
    }

    let mut q = VecDeque::new();
    q.push_back(QueueElement {
        position: input.start.clone(),
        from_portal: false,
    });

    let mut visited = HashSet::new();

    let mut score = 0;

    while !q.is_empty() {
        let element = q.pop_front().unwrap();
        let position = element.position;

        if visited.contains(&position) {
            continue
        }

        visited.insert(position.clone());

        score += 1;
        match input.get_tile(&position) {
            &Tile::Apple => score += 10,
            &Tile::Bee => score -= 5,
            &Tile::Cherry => score += 3,
            _ => ()
        }

        if position.row == 0 || position.col == 0 || position.row == input.rows - 1 || position.col == input.cols - 1 {
            return None;
        }

        if input.get_tile(&position) == &Tile::Portal && !element.from_portal {
            for portal in &input.portals {
                if portal.a == position {
                    append_if_valid(input, &walls, &mut q, portal.b.clone(), true);
                } else if portal.b == position {
                    append_if_valid(input, &walls, &mut q, portal.a.clone(), true);
                }
            }
        }

        append_if_valid(input, &walls, &mut q, Position { row: position.row - 1, col: position.col }, false);
        append_if_valid(input, &walls, &mut q, Position { row: position.row + 1, col: position.col }, false);
        append_if_valid(input, &walls, &mut q, Position { row: position.row, col: position.col - 1 }, false);
        append_if_valid(input, &walls, &mut q, Position { row: position.row, col: position.col + 1 }, false);
    }

    return Some(score);
}
