use crate::state::GameState;

pub struct Upgrade {
    pub name: &'static str,
    pub base_cost: u64,
    pub growth: f64,
    pub apply: fn(&mut GameState),
    pub owned: fn(&GameState) -> u64,
}

impl Upgrade {
    pub fn cost(&self, state: &GameState) -> u64 {
        let owned = (self.owned)(state);
        let cost = self.base_cost as f64 * self.growth.powi(owned as i32);
        cost.floor() as u64
    }

    pub fn can_buy(&self, state: &GameState) -> bool {
        state.carrots >= self.cost(state)
    }

    pub fn buy(&self, state: &mut GameState) {
        let cost = self.cost(state);
        if self.can_buy(state) {
            state.carrots -= cost;
            (self.apply)(state);
        }
    }
}

pub fn all_upgrades() -> Vec<Upgrade> {
    vec![
        Upgrade {
            name: "Harvester",
            base_cost: 10,
            growth: 1.15,
            owned: |s| s.harvesters,
            apply: |s| s.harvesters += 1,
        },
        Upgrade {
            name: "Super Harvester",
            base_cost: 100,
            growth: 1.15,
            owned: |s| s.superHarvesters,
            apply: |s| s.superHarvesters += 1,
        },
    ]
}
