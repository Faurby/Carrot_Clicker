use crate::{state::GameState, upgrades::Upgrade};
use crossterm::{
    cursor::MoveTo,
    execute,
    terminal::{Clear, ClearType},
};
use std::io::{Write, stdout};

const ART_FRAME_1: &str = r#"
             \     /
             \\   //
              )\-/(
              /o o\
             ( =Y= )
             /`-!-'\
        ____/ /___\ \
   \   /    ```    ```~~"--.,_
`-._\ /                       `~~"--.,_
----->|                                `~~"--.,_
_.-'/ \                                         ~~"--.,_
   /   \_________________________,,,,....----""""~~~~````
"#;

const ART_FRAME_2: &str = r#"
             \     /
             \\   //
              )\-/(
              /- -\
             ( =Y= )
             /`-!-'\
        ____/ /___\ \
   \   /    ```    ```~~"--.,_
`-._\ /                       `~~"--.,_
----->|                                `~~"--.,_
_.-'/ \                                         ~~"--.,_
   /   \_________________________,,,,....----""""~~~~````
"#;

pub fn draw(state: &GameState, upgrades: &[Upgrade], anim_frame: usize) {
    let art = match anim_frame {
        0 => ART_FRAME_1,
        _ => ART_FRAME_2,
    };

    let mut out = stdout();
    execute!(out, Clear(ClearType::All), MoveTo(0, 0)).unwrap();

    print!("{}", art.replace('\n', "\r\n"));
    print!("🥕 Carrots: {}\r\n", state.carrots);
    print!("🚜 Harvesters: {}\r\n", state.harvesters);
    print!("🚀 Super Harvesters: {}\r\n", state.superHarvesters);
    print!(
        "⏱️ Carrots / second: {}\r\n",
        state.harvesters + state.superHarvesters * 10
    );
    print!("\r\nUpgrades:\r\n");

    for (i, u) in upgrades.iter().enumerate() {
        print!("[{}] {} (cost: {})\r\n", i + 1, u.name, u.cost(state));
    }

    print!("\r\n[Q] Quit\r\n");

    out.flush().unwrap();
}
