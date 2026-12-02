//! Disconnect heights a poller of [`crate::Query::take_disconnect`] may still
//! need. Pollers drop from the height they get up, so only the lowest height
//! since their last poll matters.

use std::collections::VecDeque;

/// Disconnects kept. Only one lower than every later disconnect keeps a
/// slot, so a reorg that steps down keeps one.
const KEEP: usize = 16;

#[derive(Default)]
pub(crate) struct DisconnectLog {
    /// `(generation, height)`, both rising front to back. A disconnect leaves
    /// once a later one is at or below its height: a poller that has not seen
    /// it has not seen the later one either.
    lows: VecDeque<(u64, u32)>,
    /// Highest generation pushed out past [`KEEP`] (0 = none).
    lost_through: u64,
}

impl DisconnectLog {
    pub(crate) fn note(&mut self, gen: u64, height: u32) {
        while self.lows.back().is_some_and(|&(_, h)| h >= height) {
            self.lows.pop_back();
        }
        self.lows.push_back((gen, height));
        if self.lows.len() > KEEP {
            if let Some((g, _)) = self.lows.pop_front() {
                self.lost_through = g;
            }
        }
    }

    /// The newest generation and the lowest height noted after `seen`, or 0
    /// when one of those left past [`KEEP`]. `None` when nothing is new.
    pub(crate) fn take(&self, seen: u64) -> Option<(u64, u32)> {
        let &(newest, _) = self.lows.back()?;
        let &(_, low) = self.lows.iter().find(|&&(g, _)| g > seen)?;
        Some((newest, if seen < self.lost_through { 0 } else { low }))
    }
}
