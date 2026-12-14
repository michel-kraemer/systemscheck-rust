use std::collections::HashMap;
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum State {
    Ready,
    Active,
    Fading,
    Dormant,
}

fn simulate(mut grid: Vec<Vec<State>>, limit: u64) -> u64 {
    let mut seen = HashMap::new();
    seen.insert(grid.clone(), 0);
    let mut step = 0;

    while step < limit {
        let mut new_states = Vec::new();

        for x in 0..360 {
            for y in 0..360 {
                match grid[x][y] {
                    State::Ready => {
                        let mut count = 0;
                        for dx in -2_i32..=2 {
                            for dy in -2_i32..=2 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }

                                if grid[((x as i32 + 360 + dx) % 360) as usize]
                                    [((y as i32 + 360 + dy) % 360) as usize]
                                    == State::Active
                                {
                                    count += 1;
                                }
                            }
                        }

                        if count >= 3 {
                            new_states.push((x, y, State::Active));
                        }
                    }

                    State::Active => new_states.push((x, y, State::Fading)),
                    State::Fading => new_states.push((x, y, State::Dormant)),
                    State::Dormant => new_states.push((x, y, State::Ready)),
                }
            }
        }

        for (x, y, s) in new_states {
            grid[x][y] = s;
        }

        step += 1;

        if let Some(prev_step) = seen.get(&grid) {
            let cycle = step - prev_step;
            let remaining = limit - step;
            let skip_cycles = remaining / cycle;
            step += skip_cycles * cycle;
            seen.clear();
        } else {
            seen.insert(grid.clone(), step);
        }
    }

    let mut total = 0;
    for col in &grid {
        for &s in col {
            if s == State::Active || s == State::Fading {
                total += 1;
            }
        }
    }
    total
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // parse
    let mut grid = vec![vec![State::Ready; 360]; 360];
    for plankton in input.trim().split(';') {
        let (coords, state) = plankton.split_once("->").unwrap();
        let state = match state {
            "ready" => State::Ready,
            "active" => State::Active,
            "fading" => State::Fading,
            "dormant" => State::Dormant,
            _ => unreachable!(),
        };

        let (x, y) = coords[1..coords.len() - 1].split_once(", ").unwrap();
        let x = x.parse::<usize>().unwrap();
        let y = y.parse::<usize>().unwrap();

        grid[x][y] = state;
    }

    // part 1
    println!("{}", simulate(grid.clone(), 10));

    // part 2
    println!("{}", simulate(grid.clone(), 1_000_000_000));
}
