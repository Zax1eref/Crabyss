//! The living sea on the goal screen: the program that players build, with the
//! same rules for the fish, but on one thread and with a sharper picture.

pub const WIDTH: f32 = 1600.0;
pub const HEIGHT: f32 = 900.0;
const CELL: f32 = 10.0;
const COLUMNS: usize = (WIDTH / CELL) as usize;
const ROWS: usize = (HEIGHT / CELL) as usize;

/// Size of the picture in pixels.
pub const ACROSS: usize = 640;
pub const DOWN: usize = 360;
const PIXEL: f32 = WIDTH / ACROSS as f32;

#[derive(Clone, Copy)]
struct Fish {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Clone, Copy, Default)]
struct Cell {
    count: f32,
    vx: f32,
    vy: f32,
}

pub struct Sea {
    shoal: Vec<Fish>,
    grid: Vec<Cell>,
    counts: Vec<u32>,
    /// Red, green, blue and full opacity for every pixel.
    pub pixels: Vec<u8>,
    steps: u32,
}

fn dice(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 16_777_216.0
}

fn cell_of(x: f32, y: f32) -> usize {
    let column = ((x / CELL) as usize).min(COLUMNS - 1);
    let row = ((y / CELL) as usize).min(ROWS - 1);
    row * COLUMNS + column
}

fn wrap(value: f32, size: f32) -> f32 {
    if value < 0.0 {
        value + size
    } else if value >= size {
        value - size
    } else {
        value
    }
}

/// The colour of light from 0 to 63, from deep water to white.
pub fn colour(light: u32) -> [u8; 3] {
    let l = light.min(63);
    [4 + l * l / 17, 18 + l * 3 + l * l / 90, 30 + l * 3].map(|c| c.min(255) as u8)
}

impl Sea {
    pub fn new(count: usize) -> Self {
        let mut seed = 7;
        let shoal = (0..count)
            .map(|_| Fish {
                x: dice(&mut seed) * WIDTH,
                y: dice(&mut seed) * HEIGHT,
                vx: dice(&mut seed) * 4.0 - 2.0,
                vy: dice(&mut seed) * 4.0 - 2.0,
            })
            .collect();
        let mut sea = Self {
            shoal,
            grid: vec![Cell::default(); COLUMNS * ROWS],
            counts: vec![0; ACROSS * DOWN],
            pixels: vec![255; ACROSS * DOWN * 4],
            steps: 0,
        };
        // Start with shoals and not with noise, but never keep the player waiting.
        for _ in 0..(12_000_000 / count.max(1)).min(120) {
            sea.step(sea.shark());
        }
        sea
    }

    pub fn count(&self) -> usize {
        self.shoal.len()
    }

    /// Where the shark swims when nobody leads it.
    pub fn shark(&self) -> (f32, f32) {
        let a = self.steps as f32 * 0.012;
        (WIDTH * (0.5 + 0.35 * a.cos()), HEIGHT * (0.5 + 0.35 * (a * 2.0).sin()))
    }

    pub fn step(&mut self, shark: (f32, f32)) {
        self.steps = self.steps.wrapping_add(1);
        self.grid.fill(Cell::default());
        for fish in &self.shoal {
            let cell = &mut self.grid[cell_of(fish.x, fish.y)];
            cell.count += 1.0;
            cell.vx += fish.vx;
            cell.vy += fish.vy;
        }
        let grid = &mut self.grid[..];
        for cell in grid.iter_mut() {
            let count = cell.count.max(1.0);
            cell.vx /= count;
            cell.vy /= count;
        }
        let usual = (self.shoal.len() as f32 / grid.len() as f32).max(1.0);
        let size = grid.len();
        for fish in &mut self.shoal {
            let here = cell_of(fish.x, fish.y);
            let cell = grid[here];
            let near = |steps: usize| {
                let i = here + steps;
                grid[if i < size { i } else { i - size }].count
            };
            fish.vx += (cell.vx - fish.vx) * 0.06;
            fish.vy += (cell.vy - fish.vy) * 0.06;

            let pull = if cell.count < usual {
                0.08
            } else if cell.count > usual * 3.0 {
                -0.1
            } else {
                0.02
            } / usual;
            fish.vx += (near(1) - near(size - 1)) * pull;
            fish.vy += (near(COLUMNS) - near(size - COLUMNS)) * pull;

            let (dx, dy) = (fish.x - shark.0, fish.y - shark.1);
            let distance = dx * dx + dy * dy;
            if distance < 32_000.0 {
                fish.vx += dx * 50.0 / (distance + 200.0);
                fish.vy += dy * 50.0 / (distance + 200.0);
            }

            let speed = (fish.vx * fish.vx + fish.vy * fish.vy).sqrt().max(0.01);
            let change = speed.clamp(1.2, 5.0) / speed;
            fish.vx *= change;
            fish.vy *= change;
            fish.x = wrap(fish.x + fish.vx, WIDTH);
            fish.y = wrap(fish.y + fish.vy, HEIGHT);
        }
    }

    pub fn paint(&mut self) {
        self.counts.fill(0);
        for fish in &self.shoal {
            let across = ((fish.x / PIXEL) as usize).min(ACROSS - 1);
            let down = ((fish.y / PIXEL) as usize).min(DOWN - 1);
            self.counts[down * ACROSS + across] += 1;
        }
        // One fish alone has to be visible, and a crowd must not be flat white.
        let usual = self.shoal.len() as f32 / self.counts.len() as f32;
        let strength = 63.0 / (usual * 5.0).max(1.6);
        let table: Vec<[u8; 3]> = (0..64).map(colour).collect();
        for (pixel, count) in self.pixels.chunks_exact_mut(4).zip(&self.counts) {
            let light = (*count as f32 * strength) as usize;
            pixel[..3].copy_from_slice(&table[light.min(63)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_fish_gets_lost() {
        let mut sea = Sea::new(5000);
        for _ in 0..200 {
            let shark = sea.shark();
            sea.step(shark);
        }
        sea.paint();
        assert_eq!(sea.counts.iter().sum::<u32>(), 5000);
        assert!(sea.shoal.iter().all(|f| f.x.is_finite() && f.y.is_finite()));
    }
}
