use std::time::Instant;

pub struct GameState {
    pub carrots: u64,
    pub harvesters: u64,
    pub superHarvesters: u64,
    pub last_tick: Instant,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            carrots: 0,
            harvesters: 0,
            superHarvesters: 0,
            last_tick: Instant::now(),
        }
    }
}
