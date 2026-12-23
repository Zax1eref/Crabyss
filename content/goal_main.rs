// ---- from the game: this joins your parts into one program ----

/// What the fish of one grid cell do together.
#[derive(Clone, Copy, Default)]
struct Cell {
    count: u32,
    /// First the sum of the speeds, then their average.
    vx: f32,
    vy: f32,
    /// How many fish a cell has when they are spread evenly.
    usual: u32,
}

/// Every team counts its own fish on its own grid. Then the grids are added up.
fn gather(shoal: &[Fish], teams: usize) -> Vec<Cell> {
    let size = shoal.len().div_ceil(teams).max(1);
    let mut grid = vec![Cell::default(); COLUMNS * ROWS];
    std::thread::scope(|scope| {
        let count_team = |team: &[Fish]| {
            let mut grid = vec![Cell::default(); COLUMNS * ROWS];
            for fish in team {
                let cell = &mut grid[cell_of(fish.x, fish.y)];
                cell.count += 1;
                cell.vx += fish.vx;
                cell.vy += fish.vy;
            }
            grid
        };
        let work: Vec<_> = shoal.chunks(size).map(|team| scope.spawn(move || count_team(team))).collect();
        for part in work {
            for (all, one) in grid.iter_mut().zip(part.join().expect("a team panicked")) {
                all.count += one.count;
                all.vx += one.vx;
                all.vy += one.vy;
            }
        }
    });
    let usual = (shoal.len() / grid.len()).max(1) as u32;
    for cell in &mut grid {
        let count = cell.count.max(1) as f32;
        cell.vx /= count;
        cell.vy /= count;
        cell.usual = usual;
    }
    grid
}

/// Turns one fish: along with its shoal, to or from the crowd, away from the shark.
fn steer(fish: &mut Fish, grid: &[Cell], shark: (f32, f32)) {
    let here = cell_of(fish.x, fish.y);
    let cell = grid[here];
    let near = |steps: usize| {
        let i = here + steps;
        grid[if i < grid.len() { i } else { i - grid.len() }].count as f32
    };

    // Swim the way the others swim.
    fish.vx += (cell.vx - fish.vx) * 0.06;
    fish.vy += (cell.vy - fish.vy) * 0.06;

    // Look left, right, up and down for company.
    let pull = crowd(cell.count, cell.usual).pull() / cell.usual as f32;
    fish.vx += (near(1) - near(grid.len() - 1)) * pull;
    fish.vy += (near(COLUMNS) - near(grid.len() - COLUMNS)) * pull;

    // The shark counts more the closer it is.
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
}

/// Moves the whole sea one step forward.
fn step(shoal: &mut [Fish], number: usize, teams: usize) {
    let grid = gather(shoal, teams);
    swim_all(shoal, &grid, shark::place(number), teams);
}

fn paint(shoal: &[Fish], picture: &mut [u32]) {
    clear(picture);
    for fish in shoal {
        fish.draw(picture);
    }
}

/// Milliseconds for one step, measured over 20 of them.
fn measure(shoal: &mut [Fish], first: usize, teams: usize) -> f64 {
    let start = std::time::Instant::now();
    for number in first..first + 20 {
        step(shoal, number, teams);
    }
    start.elapsed().as_secs_f64() * 1000.0 / 20.0
}

/// In a terminal of your own: the sea, live, in colour.
fn show_live(shoal: &mut [Fish], mut number: usize, teams: usize, brightest: u32) {
    let mut picture = vec![0; COLUMNS * ROWS];
    let colour = |light: u8| {
        let l = light as u32;
        format!("{};{};{}", 4 + l * l / 17, 18 + l * 3 + l * l / 90, 30 + l * 3)
    };
    print!("\x1b[2J\x1b[?25l");
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while std::time::Instant::now() < end {
        let start = std::time::Instant::now();
        step(shoal, number, teams);
        let took = start.elapsed().as_secs_f64() * 1000.0;
        number += 1;
        paint(shoal, &mut picture);
        let (x, y) = shark::place(number);
        for thing in visitors(x, y) {
            thing.draw(&mut picture);
        }
        let view = View { picture: &picture };
        let mut screen = String::from("\x1b[H");
        for pair in 0..ROWS / 4 {
            let row = |n: usize| to_text(view.row(n), brightest).into_bytes();
            let (top, bottom) = (row(pair * 4), row(pair * 4 + 2));
            for column in (0..COLUMNS).step_by(2) {
                let (up, down) = (colour(top[column] - b'0'), colour(bottom[column] - b'0'));
                screen.push_str(&format!("\x1b[38;2;{up};48;2;{down}m\u{2580}"));
            }
            screen.push_str("\x1b[0m\n");
        }
        println!("{screen}{} fish, {took:.1} ms a step, {teams} threads. Ctrl+C stops it.   ", shoal.len());
        std::thread::sleep(std::time::Duration::from_millis(33).saturating_sub(start.elapsed()));
    }
    println!("\x1b[?25h");
}

// ---- main ----
fn main() -> Result<(), String> {
    use std::io::IsTerminal;

    let count = match std::env::args().nth(1) {
        Some(text) => read_size(&text)?,
        None => FISH,
    };
    let teams = std::thread::available_parallelism().map_or(1, |n| n.get());
    banner();
    println!("title: {}", sign(String::from("A million fish")).replace('\n', " "));

    let mut shoal = hatch(count);
    println!("fish: {count}");
    println!("bytes: {}", std::mem::size_of_val(&shoal[..]));
    println!("one thread: {:.2} ms", measure(&mut shoal, 0, 1));
    println!("threads: {teams}");
    println!("all threads: {:.2} ms", measure(&mut shoal, 20, teams));

    let mut picture = vec![0; COLUMNS * ROWS];
    let brightest = (count / picture.len()).max(1) as u32 * 5;
    if std::io::stdout().is_terminal() {
        show_live(&mut shoal, 40, teams, brightest);
        return Ok(());
    }

    let mut film = String::new();
    for frame in 0..36 {
        for number in 0..4 {
            step(&mut shoal, 40 + frame * 4 + number, teams);
        }
        paint(&shoal, &mut picture);
        if frame == 35 {
            println!("counted: {}", count_fish(&picture));
        }
        let (x, y) = shark::place(44 + frame * 4);
        for thing in visitors(x, y) {
            thing.draw(&mut picture);
        }
        let view = View { picture: &picture };
        for n in 0..ROWS {
            film.push_str(&to_text(view.row(n), brightest));
        }
        film.push('\n');
    }
    println!("film:\n{film}end");
    Ok(())
}
