mod common;

use std::cmp::{self};
use std::env;
use std::time::{Duration, Instant};

use rand::Rng;
// use rand::{rngs::StdRng, SeedableRng};

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use crate::common::{Input, Position, Tile, calculate_score, parse_input};

#[derive(Clone, Debug, PartialEq)]
enum Predecessor {
    Up,
    Down,
    Left,
    Right,
    Portal,
    Parent,
    Invalid
}

#[allow(unused)]
struct TimingStats {
    total_bfs_time: Duration,
    total_bfs_time2: Duration,
    total_bfs_time3: Duration,
    total_bfs_time4: Duration,
    total_generation_time: Duration,
    cached: usize,
    uncached: usize,
}

enum BfsTarget {
    Escape,
    Bee
}

fn run_bfs(input: &Input, walls: &BTreeSet<Position>, target: BfsTarget, ignore: Option<&HashSet<Position>>) -> Option<Box<[(Position, u16)]>> {
    let mut predecessors = vec![vec![Predecessor::Invalid; input.cols as usize]; input.rows as usize];

    struct QueueElement {
        position: Position,
        predecessor: Predecessor,
    }

    fn append_if_valid(input: &Input, walls: &BTreeSet<Position>, q: &mut VecDeque<QueueElement>, position: Position, predecessor: Predecessor) {
        if input.get_tile(&position) == &Tile::Water || walls.contains(&position) {
            return
        }

        q.push_back(QueueElement {
            position,
            predecessor
        });
    }

    let mut q = VecDeque::new();
    q.push_back(QueueElement {
        position: input.start.clone(),
        predecessor: Predecessor::Parent,
    });

    let mut visited = HashSet::new();
    let mut result = None;

    while !q.is_empty() {
        let element = q.pop_front().unwrap();
        let position = element.position;

        if visited.contains(&position) {
            continue
        }

        visited.insert(position.clone());

        predecessors[position.row as usize][position.col as usize] = element.predecessor.clone();

        match target {
            BfsTarget::Escape => {
                if position.row == 0 || position.col == 0 || position.row == input.rows - 1 || position.col == input.cols - 1 {
                    result = Some(position.clone());
                    break
                }
            }
            BfsTarget::Bee => {
                if *input.get_tile(&position) == Tile::Bee && !ignore.unwrap().contains(&position) {
                    result = Some(position.clone());
                    break
                }
            }
        }

        if position.row == 0 || position.col == 0 || position.row == input.rows - 1 || position.col == input.cols - 1 {
            continue
        }

        if input.get_tile(&position) == &Tile::Portal && element.predecessor != Predecessor::Portal {
            for portal in &input.portals {
                if portal.a == position {
                    append_if_valid(input, &walls, &mut q, portal.b.clone(), Predecessor::Portal);
                    break
                } else if portal.b == position {
                    append_if_valid(input, &walls, &mut q, portal.a.clone(), Predecessor::Portal);
                    break
                }
            }
        }

        if element.predecessor != Predecessor::Down {
            append_if_valid(input, &walls, &mut q, Position { row: position.row - 1, col: position.col }, Predecessor::Up);
        }
        if element.predecessor != Predecessor::Up {
            append_if_valid(input, &walls, &mut q, Position { row: position.row + 1, col: position.col }, Predecessor::Down);
        }
        if element.predecessor != Predecessor::Right {
            append_if_valid(input, &walls, &mut q, Position { row: position.row, col: position.col - 1 }, Predecessor::Left);
        }
        if element.predecessor != Predecessor::Left {
            append_if_valid(input, &walls, &mut q, Position { row: position.row, col: position.col + 1 }, Predecessor::Right);
        }
    }

    let mut nodes = None;
    if let Some(escape) = result.clone() {
        let mut nodes_vec = Vec::new();

        let mut node = escape;
        while node != input.start {
            nodes_vec.push((node.clone(), compute_wall_score(input, &node, walls)));

            let pred = &predecessors[node.row as usize][node.col as usize];
            match pred {
                Predecessor::Left => node = Position { row: node.row, col: node.col + 1 },
                Predecessor::Right => node = Position { row: node.row, col: node.col - 1 },
                Predecessor::Up => node = Position { row: node.row + 1, col: node.col },
                Predecessor::Down => node = Position { row: node.row - 1, col: node.col },
                Predecessor::Portal => {
                    for portal in &input.portals {
                        if node == portal.a {
                            node = portal.b.clone();
                            break
                        } else if node == portal.b {
                            node = portal.a.clone();
                            break
                        }
                    }
                }
                _ => panic!("{:?} {:?}", pred, node)
            }

        }

        nodes = Some(nodes_vec.into_boxed_slice());
    }

    return nodes;
}

fn compute_wall_score(input: &Input, position: &Position, walls: &BTreeSet<Position>) -> u16 {
    const WALL_CHECK_BOUNDS: isize = 4;

    if input.get_tile(&position) != &Tile::Grass || walls.contains(&position) {
        return 0
    }

    let mut discovered_walls = Vec::new();
    for i in -WALL_CHECK_BOUNDS + 1..WALL_CHECK_BOUNDS {
        for j in -WALL_CHECK_BOUNDS + 1..WALL_CHECK_BOUNDS {
            if position.row as isize + i < 0 || position.row as isize + i >= input.rows as isize || position.col as isize + j < 0 || position.col as isize + j >= input.cols as isize {
                continue
            }

            let wall_position = Position {
                row: (position.row as isize + i) as u16,
                col: (position.col as isize + j) as u16,
            };


            if input.get_tile(&wall_position) == &Tile::Water || walls.contains(&wall_position) {
                discovered_walls.push((i, j));
            }
        }
    }

    let mut min_value = WALL_CHECK_BOUNDS;
    for wall1 in &discovered_walls {
        for wall2 in &discovered_walls {
            if wall1.0 * wall2.0 < 0 || wall1.1 * wall2.1 < 0 {
                if wall1.0.abs() + wall1.1.abs() + wall2.0.abs() + wall2.1.abs() <= (wall1.0 - wall2.0).abs() + (wall1.1 - wall2.1).abs() + 1 {
                    let potential_min = cmp::min(min_value, cmp::max(wall1.0.abs(), wall1.1.abs()) + cmp::max(wall2.0.abs(), wall2.1.abs()) - 1);
                    if potential_min < min_value {
                        min_value = potential_min
                    }
                }
            }
        }
    }

    return min_value as u16;
}

fn calculate_walls_and_score(input: &Input, cache: &mut HashMap<BTreeSet<Position>, Option<Box<[(Position, u16)]>>>, score_fn: impl Fn(u16, u16, u16) -> f32, bee_score_fn: impl Fn(u16, u16, u16) -> (f32, f32), timing: &mut TimingStats) -> (BTreeSet<Position>, Option<(isize, isize)>) {
    let mut walls = BTreeSet::new();
    let mut escapes = HashSet::new();
    // let mut i = 0;
    while walls.len() < input.max_walls * 2 {
        let nodes = if let Some(nodes) = cache.get(&walls) {
            timing.cached += 1;
            nodes
        } else {
            timing.uncached += 1;
            let nodes = run_bfs(input, &walls, BfsTarget::Escape, None);
            cache.entry(walls.clone()).or_insert(nodes)
        };

        // let a = Instant::now();
        if let Some(nodes) = nodes {
            let mut min_computed = 9999999.0;
            let mut min_computed_pos = None;

            let (escape, _) = &nodes[0];
            let i = if escape.row == 0 {
                escape.col
            } else if escape.col == 0 {
                input.cols + escape.row
            } else if escape.row == input.rows - 1 {
                input.cols + input.rows + escape.col
            } else {
                input.cols + input.rows + input.cols + escape.row
            } + if escapes.contains(escape) { input.rows * 2 + input.cols * 2 } else { 0 };

            for (index, (node, wall_score)) in nodes.iter().enumerate() {
                if *input.get_tile(&node) != Tile::Grass {
                    continue
                }

                let computed = score_fn(*wall_score, index as u16, i);
                if computed < min_computed {
                    min_computed = computed;
                    min_computed_pos = Some(node.clone());
                }
            }

            escapes.insert(escape.clone());

            walls.insert(min_computed_pos.unwrap());
        } else {
            break
        }

        // timing.total_bfs_time3 += a.elapsed();
    }

    // println!("a {:?}", walls);

    let mut ignore = HashSet::new();
    while walls.len() < input.max_walls * 2 {
        let nodes = run_bfs(input, &walls, BfsTarget::Bee, Some(&ignore));

        if let Some(nodes) = nodes {
            let mut min_computed = 9999999.0;
            let mut min_computed_pos = None;

            let (bee, _) = &nodes[0];
            let i = bee.row * input.cols + bee.col;

            for (index, (node, wall_score)) in nodes.iter().enumerate() {
                if *input.get_tile(&node) != Tile::Grass {
                    continue
                }

                let (computed, threshold) = bee_score_fn(*wall_score, index as u16, i);
                if computed < threshold && computed < min_computed {
                    min_computed = computed;
                    min_computed_pos = Some(node.clone());
                }
            }

            match min_computed_pos {
                Some(min_computed_pos) => walls.insert(min_computed_pos),
                None => {
                    ignore.insert(bee.clone());
                    continue
                }
            };
        } else {
            break
        }
    }

    // println!("b {:?}", walls);

    fn bfs_calculate_score(input: &Input, walls: &mut BTreeSet<Position>) -> Option<(isize, isize)> {
        struct QueueElement {
            position: Position,
            from_portal: bool,
        }

        fn append_if_valid(input: &Input, walls: &BTreeSet<Position>, q: &mut VecDeque<QueueElement>, position: Position, from_portal: bool) {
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

        let mut actual_score = 0;

        while !q.is_empty() {
            let element = q.pop_front().unwrap();
            let position = element.position;

            if visited.contains(&position) {
                continue
            }

            visited.insert(position.clone());

            actual_score += 1;
            match input.get_tile(&position) {
                &Tile::Apple => actual_score += 10,
                &Tile::Bee => actual_score -= 5,
                &Tile::Cherry => actual_score += 3,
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

        walls.retain(|wall| {
             let mut visited_count = 0;
             for (i, j) in [(wall.row as isize - 1, wall.col as isize), (wall.row as isize + 1, wall.col as isize), (wall.row as isize, wall.col as isize - 1), (wall.row as isize, wall.col as isize + 1)] {
                 let in_bounds = i >= 0 && i < input.rows as isize && j >= 0 && j < input.cols as isize;
                 if in_bounds && visited.contains(&Position { row: i as u16, col: j as u16 }) {
                     visited_count += 1
                 }
             }

             visited_count > 0
        });

        let mut changed = true;
        while changed {
            changed = false;

            let mut wall_change = None;

            for wall in walls.iter() {
                let mut unvisited_count = 0;
                let mut unvisited_pos = None;

                if wall.row == 0 || wall.col == 0 || wall.row == input.rows - 1 || wall.col == input.cols - 1 {
                    continue
                }

                for (i, j) in [(wall.row as isize - 1, wall.col as isize), (wall.row as isize + 1, wall.col as isize), (wall.row as isize, wall.col as isize - 1), (wall.row as isize, wall.col as isize + 1)] {
                    let pos = Position { row: i as u16, col: j as u16 };
                    if !visited.contains(&pos) && !walls.contains(&pos) && *input.get_tile(&pos) != Tile::Water {
                        unvisited_count += 1;
                        if *input.get_tile(&pos) == Tile::Grass {
                            unvisited_pos = Some(pos);
                        }
                    }
                }

                if unvisited_count == 0 || (unvisited_count == 1 && unvisited_pos.is_some()) {
                    wall_change = Some((wall.clone(), if unvisited_count == 1 { unvisited_pos } else { None }));
                    break
                }
            }

            if let Some((prev, next)) = wall_change {
                walls.remove(&prev);
                visited.insert(prev);
                if let Some(next) = next {
                    walls.insert(next);
                }
                actual_score += 1;
                changed = true;
            }
        }

        let mut score = actual_score;

        let harsher_extra_wall_penalty = false;

        let a = ((walls.len().saturating_sub(input.max_walls) as isize).abs().pow(2) * if harsher_extra_wall_penalty { 10 } else { 1 }).min(100);
        score = score * (100 - a) / 100;

        return Some((score, actual_score))
    }

    // let a = Instant::now();
    let calculated = bfs_calculate_score(input, &mut walls);
    // timing.total_bfs_time4 += a.elapsed();
    return (walls, calculated);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let target_score = if args.len() > 1 {
        Some(args[1].trim().parse().unwrap_or(0))
    } else {
        None
    };

    let input = parse_input();

    let mut best_score_full = calculate_score(&input, &input.walls).unwrap();
    for i in 0..input.rows {
        for j in 0..input.cols {
            let position = Position { row: i, col: j };
            let mut tile = input.get_tile(&position);
            if input.walls.contains(&position) {
                tile = &Tile::PlacedWall;
            }

            if position == input.start {
                print!("H");
                continue
            }

            print!("{}", match tile {
                &Tile::Grass => '.',
                &Tile::Water => '#',
                &Tile::Apple => 'a',
                &Tile::Bee => 'b',
                &Tile::Cherry => 'c',
                &Tile::Portal => 'p',
                &Tile::PlacedWall => 'W',
            });
        }
        println!();
    }
    println!("{}", best_score_full);

    // if true {
    //     return
    // }

    #[derive(Clone, Debug)]
    struct Attributes {
        escape_modifiers: Box<[EscapeModifier]>,
        bee_modifiers: Box<[BeeModifier]>,
    }

    #[derive(Clone, Debug)]
    struct EscapeModifier {
        wall_multiplier: f32,
        distance_target: f32,
    }

    #[derive(Clone, Debug)]
    struct BeeModifier {
        wall_multiplier: f32,
        distance_target: f32,
        threshold: f32,
    }

    let mut timing = TimingStats {
        total_bfs_time: Duration::ZERO,
        total_bfs_time2: Duration::ZERO,
        total_bfs_time3: Duration::ZERO,
        total_bfs_time4: Duration::ZERO,
        total_generation_time: Duration::ZERO,
        cached: 0,
        uncached: 0,
    };

    let mut rng = rand::thread_rng();
    // let mut rng = StdRng::seed_from_u64(0);

    let mut generation_full = 0;

    const POPULATION_SIZE: usize = 16;

    let mut resets = 0;
    loop {
        let mut cache = HashMap::new();

        let mut best_score = isize::min_value();
        let mut population = Vec::new();
        for _ in 0..POPULATION_SIZE {
            let mut escape_modifiers = Vec::new();
            for _ in 0..(input.rows * 2 + input.cols * 2) * 2 {
                escape_modifiers.push(EscapeModifier {
                    wall_multiplier: rng.gen_range(0.5..1.5),
                    distance_target: rng.gen_range(0.0..cmp::max(input.rows, input.cols) as f32) / 4.0,
                });
            }

            let mut bee_modifiers = Vec::new();
            for _ in 0..input.rows * input.cols {
                bee_modifiers.push(BeeModifier {
                    wall_multiplier: rng.gen_range(0.5..1.5),
                    distance_target: rng.gen_range(0.0..1.0),
                    threshold: rng.gen_range(4.0..6.0),
                });
            }

            population.push(Attributes {
                escape_modifiers: escape_modifiers.into_boxed_slice(),
                bee_modifiers: bee_modifiers.into_boxed_slice()
            });
        }

        let mut max_mutation_rate: f32 = 1.0;
        let mut mutation_rate: f32 = max_mutation_rate;
        let mutation_amount = 0.5;
        let mut generation = 0;

        let mut improvement_generation = 0;

        loop {
            let mut population_scores = Vec::new();
            let generation_start = Instant::now();
            let mut walls_map = HashMap::new();
            for p in population {
                let (walls, score) = calculate_walls_and_score(&input, &mut cache, |wall_score: u16, distance: u16, i: u16| {
                    wall_score as f32 * p.escape_modifiers[i as usize].wall_multiplier + (distance as f32 - p.escape_modifiers[i as usize].distance_target).abs()
                }, |wall_score: u16, distance: u16, i: u16| {
                    (wall_score as f32 * p.bee_modifiers[i as usize].wall_multiplier + (distance as f32 - p.bee_modifiers[i as usize].distance_target).abs(), p.bee_modifiers[i as usize].threshold)
                }, &mut timing);


                for wall in &walls {
                    let value = walls_map.entry(wall.clone()).or_insert(0);
                    *value += 1;
                }

                population_scores.push((if score.is_some() { score.unwrap() } else { (0, 0) }, walls, p));
            }

            for p in population_scores.iter_mut() {
                let mut sameness = 0;
                for wall in &p.1 {
                    sameness += walls_map.get(wall).unwrap_or(&0);
                }

                sameness /= input.max_walls;
                sameness = sameness * 50 / POPULATION_SIZE;
                // p.0.0 *= p.0.0;
                p.0.0 = p.0.0 + p.0.0 / sameness.max(1) as isize;
            }
            timing.total_generation_time += generation_start.elapsed();
            generation_full += 1;
            generation += 1;

            population_scores.sort_by_key(|p| p.0);
            population_scores.reverse();

            // println!("{:?}", population_scores.iter().map(|p| (p.0.1, p.1.len())).collect::<Vec<_>>());

            let mut generation_top_score_index = None;
            for (i, p) in population_scores.iter().enumerate() {
                if p.0.1 > best_score && p.1.len() <= input.max_walls {
                    generation_top_score_index = Some(i);
                    break
                }
            }

            if let Some(generation_top_score_index) = generation_top_score_index {
                improvement_generation = generation;
                best_score = population_scores[generation_top_score_index].0.1;

                if best_score > best_score_full {
                    best_score_full = best_score;

                    let walls = &population_scores[generation_top_score_index].1;
                    for i in 0..input.rows {
                        for j in 0..input.cols {
                            let position = Position { row: i, col: j };
                            let mut tile = input.get_tile(&position);
                            if walls.contains(&position) {
                                tile = &Tile::PlacedWall;
                            }

                            if position == input.start {
                                print!("H");
                                continue
                            }

                            print!("{}", match tile {
                                &Tile::Grass => '.',
                                &Tile::Water => '#',
                                &Tile::Apple => 'a',
                                &Tile::Bee => 'b',
                                &Tile::Cherry => 'c',
                                &Tile::Portal => 'p',
                                &Tile::PlacedWall => 'W',
                            });
                        }
                        println!();
                    }
                    println!("{} ({} resets; {} generations; {:?} generation_time)", best_score, resets, generation_full, timing.total_generation_time);

                    if let Some(target_score) = target_score && best_score >= target_score {
                        return
                    }
                }

                mutation_rate *= 0.5;
            }

            let mut population_new = Vec::new();

            // let mut added = 0;
            // for i in 0..POPULATION_SIZE / 2 {
            //     let p = &population_scores[i];

            //     if p.1.len() <= input.max_walls {
            //         population_new.push(p.2.clone());
            //         added += 1;
            //     }

            //     if added == 8 {
            //         break
            //     }
            // }

            // No breeding
            for _ in 0..POPULATION_SIZE / 2 {
                let p = &population_scores[POPULATION_SIZE - 1 - rng.gen_range(0.0 as f64..((POPULATION_SIZE * POPULATION_SIZE) as f64)).sqrt() as usize].2;

                let mut escape_modifiers = Vec::new();
                for j in 0..(input.rows as usize * 2 + input.cols as usize * 2) * 2 {
                    escape_modifiers.push(EscapeModifier {
                        wall_multiplier: (p.escape_modifiers[j].wall_multiplier * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }).min(1.5),
                        distance_target: p.escape_modifiers[j].distance_target * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - mutation_amount..1.0 + mutation_amount) } else { 1.0 },
                    });
                }

                let mut bee_modifiers = Vec::new();
                for j in 0..input.rows as usize * input.cols as usize {
                    bee_modifiers.push(BeeModifier {
                        wall_multiplier: (p.bee_modifiers[j].wall_multiplier * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }).min(1.5),
                        distance_target: p.bee_modifiers[j].distance_target * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - mutation_amount..1.0 + mutation_amount) } else { 1.0 },
                        threshold: (p.bee_modifiers[j].threshold * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }),
                    });
                }

                population_new.push(Attributes {
                    escape_modifiers: escape_modifiers.into_boxed_slice(),
                    bee_modifiers: bee_modifiers.into_boxed_slice()
                });
            }

            // Breeding
            for _ in 0..POPULATION_SIZE / 2 {
                let p1 = &population_scores[POPULATION_SIZE - 1 - rng.gen_range(0.0 as f64..((POPULATION_SIZE * POPULATION_SIZE) as f64)).sqrt() as usize].2;
                let p2 = &population_scores[POPULATION_SIZE - 1 - rng.gen_range(0.0 as f64..(POPULATION_SIZE * POPULATION_SIZE) as f64).sqrt() as usize].2;

                let mut escape_modifiers = Vec::new();
                for j in 0..(input.rows as usize * 2 + input.cols as usize * 2) * 2 {
                    let wall_multiplier = (p1.escape_modifiers[j].wall_multiplier + p2.escape_modifiers[j].wall_multiplier) / 2.0;
                    let distance_target = (p1.escape_modifiers[j].distance_target + p2.escape_modifiers[j].distance_target) / 2.0;

                    escape_modifiers.push(EscapeModifier {
                        wall_multiplier: (wall_multiplier * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }).min(1.5),
                        distance_target: distance_target * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - mutation_amount..1.0 + mutation_amount) } else { 1.0 },
                    });
                }

                let mut bee_modifiers = Vec::new();
                for j in 0..input.rows as usize * input.cols as usize {
                    let wall_multiplier = (p1.bee_modifiers[j].wall_multiplier + p2.bee_modifiers[j].wall_multiplier) / 2.0;
                    let distance_target = (p1.bee_modifiers[j].distance_target + p2.bee_modifiers[j].distance_target) / 2.0;
                    let threshold = (p1.bee_modifiers[j].threshold + p2.bee_modifiers[j].threshold) / 2.0;

                    bee_modifiers.push(BeeModifier {
                        wall_multiplier: (wall_multiplier * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }).min(1.5),
                        distance_target: distance_target * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - mutation_amount..1.0 + mutation_amount) } else { 1.0 },
                        threshold: (threshold * if rng.gen_bool(mutation_rate as f64) { rng.gen_range(1.0 - (mutation_amount / 4.0)..1.0 + (mutation_amount / 4.0)) } else { 1.0 }),
                    });
                }

                population_new.push(Attributes {
                    escape_modifiers: escape_modifiers.into_boxed_slice(),
                    bee_modifiers: bee_modifiers.into_boxed_slice()
                });
            }

            population = population_new;

            if generation - improvement_generation > 1024 {
                break
            }

            mutation_rate = (mutation_rate * 1.3).min(max_mutation_rate);
        }

        println!("resetting");
        resets += 1;
    }
}
