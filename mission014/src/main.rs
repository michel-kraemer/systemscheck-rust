use std::collections::HashSet;
use std::fs;

fn sample(grid: &[i32], width: usize, x: usize, y: usize, limit: i32) -> u8 {
    let mut v = 0;
    if grid[y * width + x] >= limit {
        v |= 1;
    };
    if grid[y * width + x + 1] >= limit {
        v |= 1 << 1;
    };
    if grid[(y + 1) * width + x] >= limit {
        v |= 1 << 2;
    };
    if grid[(y + 1) * width + x + 1] >= limit {
        v |= 1 << 3;
    };
    v
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    let lines = input.lines().collect::<Vec<_>>();
    let height = lines.len();
    let grid = lines
        .into_iter()
        .flat_map(|l| {
            l.split_ascii_whitespace()
                .map(|i| i.parse::<i32>().unwrap())
        })
        .collect::<Vec<_>>();
    let width = grid.len() / height;

    let max = *grid.iter().max().unwrap();

    let mut total1 = 0;
    let mut all_contours = HashSet::new();
    let mut seen = vec![false; width * height];
    for limit in (0..=max).rev() {
        seen.fill(false);

        for y in 0..height - 1 {
            for x in 0..width - 1 {
                if seen[(y * width + x) as usize] {
                    continue;
                }

                let mut v = sample(&grid, width, x, y, limit);
                if v == 0 || v >= 15 {
                    continue;
                }

                // trace the contour counterclockwise
                let mut contour = Vec::new();
                let mut px = x;
                let mut py = y;
                let mut prev_dx = 0;
                let mut prev_dy = 0;
                loop {
                    seen[(py * width + px) as usize] = true;
                    contour.push((px, py));

                    let (dx, dy) = match v {
                        // right edges: '/', '|' , '\' => go up
                        1 | 5 | 13 => (0, -1),

                        // left edges: '/', '|' , '\' => go down
                        8 | 10 | 11 => (0, 1),

                        // top edges: '\', '_' , '/' => go left
                        4 | 12 | 14 => (-1, 0),

                        // bottom edges: '\', '_' , '/' => go right
                        2 | 3 | 7 => (1, 0),

                        // saddle point '//' => If we are currently going down,
                        // go left. Otherwise, go right.
                        6 => {
                            //
                            if prev_dx == 0 && prev_dy == 1 {
                                (-1, 0)
                            } else {
                                (1, 0)
                            }
                        }

                        // saddle point '\\' => If we are currently going left,
                        // go up. Otherwise, go down.
                        9 => {
                            if prev_dx == -1 && prev_dy == 0 {
                                (0, -1)
                            } else {
                                (0, 1)
                            }
                        }

                        _ => unreachable!(),
                    };

                    px = px.wrapping_add_signed(dx);
                    py = py.wrapping_add_signed(dy);
                    if (px, py) == (x, y) {
                        break;
                    }

                    prev_dx = dx;
                    prev_dy = dy;

                    v = sample(&grid, width, px, py, limit);
                }

                // part 1
                if limit == 0 {
                    total1 += contour.len();
                }

                all_contours.insert(contour);
            }
        }
    }

    println!("{total1}");
    println!("{}", all_contours.len());
}
