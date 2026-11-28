mod figure;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use figure::Figure;
use std::time::{Duration, Instant};

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;

    let mut current_score: i32 = 0;
    let mut next_figure = Figure::new();
    let mut field = [[false; 10]; 20];

    let tick_rate = Duration::from_millis(500);
    let mut last_tick = Instant::now();

    loop {
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Left | KeyCode::Char('a') => {
                            if next_figure.can_move(-1, 0, &field) {
                                next_figure.x -= 1;
                            }
                        }
                        KeyCode::Right | KeyCode::Char('d') => {
                            if next_figure.can_move(1, 0, &field) {
                                next_figure.x += 1;
                            }
                        }
                        KeyCode::Down | KeyCode::Char('s') => {
                            if next_figure.can_move(0, 1, &field) {
                                next_figure.y += 1;
                            }
                        }
                        KeyCode::Up | KeyCode::Char('w') | KeyCode::Char(' ') => {
                            next_figure.rotate(&mut field);
                        }
                        KeyCode::Esc | KeyCode::Char('q') => {
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            if next_figure.can_move(0, 1, &field) {
                next_figure.update_figure(&mut field);
            } else {
                next_figure.save(&mut field);
                let cleared_rows : i32 = next_figure.clear_rows(&mut field);

                current_score = update_score(current_score, cleared_rows);
                next_figure = Figure::new();

                if !next_figure.can_move(0, 0, &field) {
                    draw_field(&next_figure, current_score, &field);
                    println!("Game Over! Final score: {}\r", current_score);
                    break;
                }
            }
            last_tick = Instant::now();
        }

        draw_field(&next_figure, current_score, &field);
    }

    disable_raw_mode()?;
    Ok(())
}

fn draw_field(figure: &Figure, score: i32, field: &[[bool; 10]; 20]) {
    print!("\x1B[H");
    println!("+--------------------+");
    println!("| Tetris CLI  {:>6} |", score);
    println!("+--------------------+");

    for y in 0..20 {
        print!("|");
        for x in 0..10 {
            if figure.occupies(x, y) || field[y as usize][x as usize] {
                print!("▣ ");
            } else {
                print!("  ");
            }
        }
        println!("|");
    }
    println!("+--------------------+");
}

fn update_score(mut current_score: i32, amount_of_rows : i32) -> i32 {
    let points_to_add : i32 = amount_of_rows * 10;
    current_score += points_to_add;
    current_score
}