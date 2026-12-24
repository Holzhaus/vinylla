// Copyright (c) 2026 Jan Holthuis <holthuis.jan@gmail.com> et al.
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Memory-efficient lookup of LFSR states

use crate::lfsr::FibonacciLfsr;

/// Maximum number of states that are stored in the lookup table.
///
/// Fewer states need less memory, but more steps to look up a position.
const MAX_CHECKPOINTS: usize = 1024;

/// A state of the LFSR and its position in the sequence.
#[derive(Debug, Clone, Copy)]
struct Checkpoint {
    state: u32,
    position: u32,
}

/// Maps the states of a maximum length LFSR to their positions in the sequence.
///
/// Storing all states would need several megabytes of memory. Instead, only some states with the
/// same distance to each other are stored as checkpoints. To look up any other state, the LFSR is
/// advanced until it reaches the next checkpoint.
#[derive(Debug)]
pub struct PositionLookup {
    /// The first `len` items are sorted by state, the others are unused.
    checkpoints: [Checkpoint; MAX_CHECKPOINTS],
    len: usize,
    /// Distance between the positions of two checkpoints.
    interval: u32,
    /// Number of states in the sequence.
    period: u32,
    size: usize,
    taps: u32,
}

impl PositionLookup {
    /// Create a lookup table for the sequence that starts with the state of `lfsr`.
    pub fn new(mut lfsr: FibonacciLfsr) -> Self {
        let FibonacciLfsr {
            size,
            state: seed,
            taps,
        } = lfsr;
        let period = 2u32.pow(size as u32) - 1;
        let interval = period.div_ceil(MAX_CHECKPOINTS as u32);

        let mut checkpoints = [Checkpoint {
            state: 0,
            position: 0,
        }; MAX_CHECKPOINTS];
        let mut len = 0;
        for position in 0..period {
            if position.is_multiple_of(interval) {
                checkpoints[len] = Checkpoint {
                    state: lfsr.state,
                    position,
                };
                len += 1;
            }
            lfsr.advance();
            debug_assert!(
                (lfsr.state == seed) == (position == period - 1),
                "LFSR does not have the maximum period length"
            );
        }
        checkpoints[..len].sort_unstable_by_key(|checkpoint| checkpoint.state);

        Self {
            checkpoints,
            len,
            interval,
            period,
            size,
            taps,
        }
    }

    /// Number of states in the sequence.
    pub fn period(&self) -> u32 {
        self.period
    }

    /// Returns the position of `state`, or `None` if it is not part of the sequence.
    pub fn position(&self, state: u32) -> Option<u32> {
        // This state is never reached, because the LFSR would be stuck in it.
        if state == 0 {
            return None;
        }

        let checkpoints = &self.checkpoints[..self.len];
        let mut lfsr = FibonacciLfsr {
            size: self.size,
            state,
            taps: self.taps,
        };
        for steps in 0..self.interval {
            if let Ok(index) =
                checkpoints.binary_search_by_key(&lfsr.state, |checkpoint| checkpoint.state)
            {
                // The checkpoint at position 0 also follows the last states of the sequence.
                let position = checkpoints[index].position;
                return Some(if position >= steps {
                    position - steps
                } else {
                    self.period - (steps - position)
                });
            }
            lfsr.advance();
        }

        None
    }
}

#[cfg(test)]
mod test {
    use super::{FibonacciLfsr, MAX_CHECKPOINTS, PositionLookup};
    use crate::SERATO_CONTROL_CD_1_0_0;

    fn test_positions(mut lfsr: FibonacciLfsr, step: u32) {
        let lookup = PositionLookup::new(lfsr.clone());
        assert!(lookup.len <= MAX_CHECKPOINTS);
        assert_eq!(lookup.position(0), None);
        for position in 0..lookup.period() {
            // Always check the end of the sequence, where the next checkpoint is the first one.
            if position.is_multiple_of(step) || position + 5 > lookup.period() {
                assert_eq!(lookup.position(lfsr.state), Some(position));
            }
            lfsr.advance();
        }
    }

    #[test]
    fn test_all_positions() {
        // All states of the first one are checkpoints, but not those of the second one
        for (size, taps) in [(8, 0b00011101), (12, 0b000100000111)] {
            test_positions(
                FibonacciLfsr {
                    size,
                    state: 1,
                    taps,
                },
                1,
            );
        }
    }

    #[test]
    fn test_serato_control_cd_1_0_0_positions() {
        let format = SERATO_CONTROL_CD_1_0_0;
        test_positions(
            FibonacciLfsr {
                size: format.size,
                state: format.seed,
                taps: format.taps,
            },
            997,
        );
    }
}
