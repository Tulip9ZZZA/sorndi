/// Pure classroom countdown timer state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassTimer {
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub running: bool,
}

impl ClassTimer {
    pub fn new(minutes: u32, seconds: u32) -> Self {
        let total = minutes.saturating_mul(60).saturating_add(seconds);
        Self {
            total_secs: total,
            remaining_secs: total,
            running: false,
        }
    }

    pub fn start(&mut self) {
        if self.remaining_secs > 0 {
            self.running = true;
        }
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn reset(&mut self) {
        self.remaining_secs = self.total_secs;
        self.running = false;
    }

    pub fn tick(&mut self, elapsed_secs: u32) -> bool {
        if !self.running {
            return false;
        }
        self.remaining_secs = self.remaining_secs.saturating_sub(elapsed_secs);
        if self.remaining_secs == 0 {
            self.running = false;
            return true;
        }
        false
    }

    pub fn formatted(&self) -> String {
        format!(
            "{:02}:{:02}",
            self.remaining_secs / 60,
            self.remaining_secs % 60
        )
    }
}

/// Deterministic LCG (no external RNG crate needed) for fair classroom draws.
fn next_u64(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

/// Fair non-repeating deck: every student/keyword is picked once before any repeats.
#[derive(Debug, Clone)]
pub struct FairPicker {
    pool: Vec<String>,
    remaining: Vec<String>,
    seed: u64,
}

impl FairPicker {
    pub fn new(items: Vec<String>, seed: u64) -> Self {
        Self {
            remaining: items.clone(),
            pool: items,
            seed: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn pick_next(&mut self) -> Option<String> {
        if self.pool.is_empty() {
            return None;
        }
        if self.remaining.is_empty() {
            self.remaining = self.pool.clone();
        }
        let idx = (next_u64(&mut self.seed) as usize) % self.remaining.len();
        Some(self.remaining.swap_remove(idx))
    }
}

/// Splits a list of names into `team_count` balanced teams.
pub fn split_balanced_teams(names: &[String], team_count: usize, seed: u64) -> Vec<Vec<String>> {
    if names.is_empty() || team_count == 0 {
        return Vec::new();
    }
    let k = team_count.min(names.len());
    let mut shuffled = names.to_vec();
    let mut rng = if seed == 0 {
        0xA5A5_5A5A_1234_5678
    } else {
        seed
    };
    for i in (1..shuffled.len()).rev() {
        let j = (next_u64(&mut rng) as usize) % (i + 1);
        shuffled.swap(i, j);
    }
    let mut teams = vec![Vec::new(); k];
    for (idx, name) in shuffled.into_iter().enumerate() {
        teams[idx % k].push(name);
    }
    teams
}
