mod state;
mod ui;
mod upgrades;

use crossterm::{
    event::{Event, KeyCode, poll, read},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use state::GameState;
use std::time::{Duration, Instant};
use upgrades::all_upgrades;

fn main() -> crossterm::Result<()> {
    let mut anim_frame: usize = 0;
    let mut last_anim = Instant::now();

    enable_raw_mode()?;
    let _cleanup = scopeguard::guard((), |_| {
        disable_raw_mode().unwrap();
    });

    let mut state = GameState::new();
    let upgrades = all_upgrades();

    loop {
        // auto harvest
        let elapsed = state.last_tick.elapsed().as_secs();
        if elapsed > 0 {
            state.carrots += elapsed * state.harvesters;
            state.carrots += elapsed * state.superHarvesters * 10;
            state.last_tick += Duration::from_secs(elapsed);
        }

        // animation
        let frame_duration = match anim_frame {
            0 => Duration::from_millis(2500), // eyes open (wait longer)
            _ => Duration::from_millis(120),  // blink (fast)
        };

        if last_anim.elapsed() >= frame_duration {
            anim_frame = (anim_frame + 1) % 2;
            last_anim = Instant::now();
        }

        ui::draw(&state, &upgrades, anim_frame);

        if poll(Duration::from_millis(50))? {
            if let Event::Key(key) = read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(' ') => state.carrots += 1,
                    KeyCode::Char(c @ '1'..='9') => {
                        let idx = (c as usize) - ('1' as usize);
                        if let Some(upgrade) = upgrades.get(idx) {
                            upgrade.buy(&mut state);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
