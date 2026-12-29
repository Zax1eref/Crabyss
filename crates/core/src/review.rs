//! When a cleared stage comes back for review, and how many days in a row the
//! player has been diving. Days are counted from 1970, in the player's own time.

use serde::{Deserialize, Serialize};

/// Days until the next review, after each review that went well.
const STEPS: [u32; 4] = [1, 3, 10, 30];
/// Enough to remember, few enough to finish before new stages.
pub const A_DAY: u32 = 5;

/// How well one stage is remembered. The default is due at once, which suits
/// stages that were cleared before reviews existed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    step: usize,
    pub due: u32,
}

impl Memory {
    pub fn new(today: u32) -> Self {
        Self { step: 0, due: today + STEPS[0] }
    }

    /// Looking at the solution starts the stage again from the first step.
    #[must_use]
    pub fn reviewed(self, today: u32, from_memory: bool) -> Self {
        if !from_memory {
            return Self::new(today);
        }
        let step = self.step + 1;
        // After the last step the stage is known by heart and never comes back.
        Self { step, due: STEPS.get(step).map_or(u32::MAX, |days| today + days) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Diary {
    last: u32,
    days: u32,
    /// Reviews done on the last day.
    reviews: u32,
}

impl Diary {
    /// Call it for every stage that was cleared or reviewed.
    pub fn dive(&mut self, today: u32) {
        if self.last != today {
            self.days = if self.last + 1 == today { self.days + 1 } else { 1 };
            self.last = today;
            self.reviews = 0;
        }
    }

    pub fn review(&mut self, today: u32) {
        self.dive(today);
        self.reviews += 1;
    }

    /// Days in a row. Yesterday still counts, because today is not over.
    pub fn streak(&self, today: u32) -> u32 {
        if today <= self.last + 1 { self.days } else { 0 }
    }

    pub fn reviews_left(&self, today: u32) -> usize {
        let done = if self.last == today { self.reviews } else { 0 };
        A_DAY.saturating_sub(done) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_comes_back_later_each_time() {
        let mut m = Memory::new(100);
        let mut due = vec![m.due];
        for _ in 0..4 {
            m = m.reviewed(m.due, true);
            due.push(m.due);
        }
        assert_eq!(due, [101, 104, 114, 144, u32::MAX]);
        assert_eq!(m.reviewed(200, false), Memory::new(200));
    }

    #[test]
    fn days_in_a_row() {
        let mut d = Diary::default();
        assert_eq!(d.streak(20_000), 0);
        d.dive(20_000);
        d.review(20_000);
        d.review(20_001);
        assert_eq!((d.streak(20_001), d.streak(20_002), d.streak(20_003)), (2, 2, 0));
        assert_eq!((d.reviews_left(20_001), d.reviews_left(20_002)), (4, 5));
        d.dive(20_005);
        assert_eq!(d.streak(20_005), 1);
    }
}
