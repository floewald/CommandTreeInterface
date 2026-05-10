use std::time::{SystemTime, UNIX_EPOCH};

// Reference new moon: 2000-01-06 18:14 UTC = 947 182 440 s since Unix epoch.
// Synodic month = 29.530 589 days = 2 551 443 s (rounded to nearest second).
const KNOWN_NEW_MOON: u64 = 947_182_440;
const SYNODIC_SECS: u64 = 2_551_443;

#[derive(Clone, Copy)]
pub struct MoonPhase {
    pub name: &'static str,
    pub symbol: &'static str,
}

// 8 equal slices of the synodic month, indexed 0-7 starting at new moon.
static PHASES: [MoonPhase; 8] = [
    MoonPhase {
        name: "New Moon",
        symbol: "○",
    },
    MoonPhase {
        name: "Wax. Crescent",
        symbol: "◑",
    },
    MoonPhase {
        name: "First Quarter",
        symbol: "◑",
    },
    MoonPhase {
        name: "Wax. Gibbous",
        symbol: "●",
    },
    MoonPhase {
        name: "Full Moon",
        symbol: "●",
    },
    MoonPhase {
        name: "Wan. Gibbous",
        symbol: "◐",
    },
    MoonPhase {
        name: "Last Quarter",
        symbol: "◐",
    },
    MoonPhase {
        name: "Wan. Crescent",
        symbol: "○",
    },
];

pub fn current() -> MoonPhase {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let elapsed = secs.saturating_sub(KNOWN_NEW_MOON);
    let phase_secs = elapsed % SYNODIC_SECS;
    // Map 0..SYNODIC_SECS → 0..8 without floating point.
    let idx = ((phase_secs * 8) / SYNODIC_SECS) as usize;
    PHASES[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_returns_valid_phase() {
        let p = current();
        assert!(!p.name.is_empty());
        assert!(!p.symbol.is_empty());
    }

    #[test]
    fn phase_at_known_new_moon_is_new() {
        // At the reference timestamp, elapsed = 0, idx = 0 → New Moon.
        let elapsed = 0u64;
        let idx = ((elapsed * 8) / SYNODIC_SECS) as usize;
        assert_eq!(PHASES[idx].name, "New Moon");
    }

    #[test]
    fn full_moon_is_at_phase_index_four() {
        // Index 4 is Full Moon. Verify the lookup table is correct.
        assert_eq!(PHASES[4].name, "Full Moon");
    }

    #[test]
    fn phase_calculation_reaches_full_moon() {
        // idx=4 starts when (elapsed*8)/SYNODIC_SECS first equals 4.
        // That requires elapsed >= ceil(4*SYNODIC_SECS/8).
        // For SYNODIC_SECS=2_551_443 (odd): threshold = 4*SYNODIC_SECS/8 + 1.
        let threshold = 4 * SYNODIC_SECS / 8 + 1;
        let idx = ((threshold * 8) / SYNODIC_SECS) as usize;
        assert_eq!(PHASES[idx].name, "Full Moon");
    }

    #[test]
    fn phase_index_always_in_range() {
        for secs in [0u64, SYNODIC_SECS - 1, SYNODIC_SECS, SYNODIC_SECS * 100] {
            let elapsed = secs % SYNODIC_SECS;
            let idx = ((elapsed * 8) / SYNODIC_SECS) as usize;
            assert!(idx < 8, "idx {} out of range for elapsed {}", idx, secs);
        }
    }
}
