//! One ungraded practice card with an independent solution preview.
use std::time::Duration;

use kf_core::{card::Card, grid::CellGrid, key::Key, KeyOutcome};

use crate::{fixtures, goal::Goal, pack, stock, Tmux};

pub struct Drill {
    card: Card<Goal>,
    answer: Vec<Key>,
    goal_grid: CellGrid,
    start: Tmux,
    live: Tmux,
    recent: Vec<Key>,
}

impl Drill {
    pub fn new(card: &Card<Goal>) -> Result<Self, String> {
        let server =
            fixtures::get(&card.start).ok_or_else(|| format!("Unknown fixture: {}", card.start))?;
        let start = Tmux::new(server, stock::tables().clone());
        let answer = pack::canonical_keys(card);
        let mut solution = start.clone();
        for key in &answer {
            solution.key(key);
        }
        if !card.goal.met(solution.server()) {
            return Err(format!("Unreachable goal for {}", card.id));
        }
        Ok(Self {
            card: card.clone(),
            answer,
            goal_grid: solution.grid(),
            live: start.clone(),
            start,
            recent: Vec::new(),
        })
    }

    pub fn reset(&mut self) {
        self.live = self.start.clone();
        self.recent.clear();
    }

    pub fn key(&mut self, key: &Key, at: Duration) -> KeyOutcome {
        if self.recent.len() == 4 {
            self.recent.remove(0);
        }
        self.recent.push(*key);
        self.live.key_at(key, at)
    }

    pub fn met(&self) -> bool {
        self.card.goal.met(self.live.server())
    }

    pub fn grid(&self) -> CellGrid {
        self.live.grid()
    }

    pub fn goal_grid(&self) -> &CellGrid {
        &self.goal_grid
    }

    pub fn card(&self) -> &Card<Goal> {
        &self.card
    }

    pub fn answer(&self) -> &[Key] {
        &self.answer
    }

    pub fn recent(&self) -> &[Key] {
        &self.recent
    }

    pub fn prefix_pending(&self) -> bool {
        self.live.prefix_pending()
    }

    pub fn repeat_remaining(&self, at: Duration) -> Option<Duration> {
        self.live.repeat_remaining(at)
    }

    pub fn pane_count(&self) -> Option<usize> {
        Some(
            self.live
                .server()
                .attached_session()?
                .current_window()?
                .panes
                .len(),
        )
    }
}
