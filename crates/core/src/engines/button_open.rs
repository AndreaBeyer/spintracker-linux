//! Post-session button tendencies. No result is persisted as a player label.
use super::actions::{parse_actions, ActionKind};
use super::preflop_line::strip_timestamp;
use crate::parsers::regex;
use serde::Serialize;

pub const MIN_BB: u32 = 15;
pub const MAX_BB: u32 = 25;
pub const MIN_SAMPLE: u64 = 50;
pub const MIN_LIMP_PERCENT: u64 = 20;

#[derive(Default, Serialize)]
pub struct Sample {
    opportunities: u64,
    limps: u64,
    raises: u64,
}

enum Opening {
    Fold,
    Limp,
    Raise,
}

fn opening(button: &str, text: &str, bb: f64) -> Option<Opening> {
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.strip_suffix(" has the button") == Some(button) {
            continue;
        }
        // Parsing the whole street would silently skip an unknown first decision.
        let Some(action) = parse_actions(line).pop() else {
            let raw = strip_timestamp(line);
            let tail = raw.strip_prefix(button)?.strip_prefix([':', ' '])?.trim();
            return regex!(r"(?i)^(?:is |goes )?all-in\b").is_match(tail).then_some(Opening::Raise);
        };
        if action.kind == ActionKind::Post {
            if !action.is_ante && (action.player == button || action.amount? > bb || action.amount? <= 0.0) {
                return None;
            }
            continue;
        }
        if action.player != button {
            return None;
        }
        return match action.kind {
            ActionKind::Fold => Some(Opening::Fold),
            ActionKind::Call if action.amount == Some(bb) && !action.is_all_in => Some(Opening::Limp),
            ActionKind::Raise if action.amount_to.map_or(true, |to| to > bb) => Some(Opening::Raise),
            ActionKind::Bet if action.is_all_in || action.amount_to? > bb => Some(Opening::Raise),
            _ => None,
        };
    }
    None
}

impl Sample {
    pub fn record(&mut self, button: &str, stacks: [f64; 3], blinds: &str, text: &str) {
        if stacks.iter().any(|s| !s.is_finite() || *s <= 0.0) {
            return;
        }
        // Avoid the general blind parser's last-number fallback and integer rounding.
        let Some(pair) = regex!(r"^\s*\d+(?:\.\d+)?\s*/\s*(\d+(?:\.\d+)?)(?:\s|$)").captures(blinds) else { return };
        let Ok(bb) = pair[1].parse::<f64>() else { return };
        let [btn, sb, big] = stacks;
        let depth = btn.min(sb.max(big)) / bb;
        if !(f64::from(MIN_BB)..=f64::from(MAX_BB)).contains(&depth) {
            return;
        }
        match opening(button, text, bb) {
            Some(Opening::Limp) => self.limps += 1,
            Some(Opening::Raise) => self.raises += 1,
            Some(Opening::Fold) => (),
            None => return,
        }
        self.opportunities += 1;
    }

    pub fn probable(&self) -> Option<bool> {
        (self.opportunities >= MIN_SAMPLE).then_some(
            self.limps * 100 >= MIN_LIMP_PERCENT * self.opportunities && self.limps > self.raises,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_bounds_use_the_deepest_opponent_and_only_the_first_decision() {
        let mut sample = Sample::default();
        sample.record("A", [600., 100., 300.], "10/20", "B posts small blind 10\nC posts big blind 20\nA calls 20\nB raises to 80\nA raises to 600");
        sample.record("A", [500., 700., 100.], "10/20", "12:00:00 - A: Raises to 500 and is all-in");
        sample.record("A", [400.; 3], "10/20", "A has the button\nA folds");
        sample.record("A", [400.; 3], "10/20", "A is all-in");
        assert_eq!((sample.opportunities, sample.limps, sample.raises), (4, 1, 2));
    }

    #[test]
    fn incomplete_or_already_opened_hands_are_excluded() {
        let mut sample = Sample::default();
        for action in ["", "B raises to 40\nA calls 20", "A unknown\nA folds", "A calls", "A calls 10", "A checks", "B posts BB 20"] {
            sample.record("A", [400.; 3], "10/20", action);
        }
        for stacks in [[299.; 3], [501.; 3], [400., 0., 400.]] {
            sample.record("A", stacks, "10/20", "A folds");
        }
        sample.record("A", [400.; 3], "unknown ante 20", "A folds");
        assert_eq!(sample.opportunities, 0);
    }

    #[test]
    fn sample_and_limp_thresholds_are_inclusive_but_ties_fail() {
        let mut sample = Sample { opportunities: 49, limps: 10, raises: 9 };
        assert_eq!(sample.probable(), None);
        sample.record("A", [400.; 3], "10/20", "A folds");
        assert_eq!(sample.probable(), Some(true));
        sample.raises = 10;
        assert_eq!(sample.probable(), Some(false));
        sample.raises = 0;
        sample.opportunities = 51;
        assert_eq!(sample.probable(), Some(false));
    }
}
