// Copyright (c) 2026 Jan Holthuis <holthuis.jan@gmail.com> et al.
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! The [`Bitstream` struct](Bitstream) processes bits and maps them to positions within the
//! periodic output stream of a [LFSR](crate::lfsr).

use crate::{bits, lfsr::FibonacciLfsr, lookup::PositionLookup};

/// Maps a bitstream to a position in the underlying lookup table.
///
/// The [`Bitstream` struct](Bitstream) uses an n-bit LFSR to populate a [lookup table
/// (LUT)](PositionLookup), which can then be used to retrieve a position for some n-bit sequence.
/// The lookup table is only needed if the position does not follow from the previous one.
#[derive(Debug)]
pub struct Bitstream {
    lookup: PositionLookup,
    /// The LFSR that generates the timecode. Its state are the most recently processed bits.
    lfsr: FibonacciLfsr,
    /// Position of the current state, or `None` if the bitstream is considered invalid.
    position: Option<u32>,
    valid_bits: usize,
}

impl Bitstream {
    /// Create a timecode bitstream using a maximum length LFSR with `size` bits.
    pub fn new(size: usize, seed: u32, taps: u32) -> Self {
        let lfsr = FibonacciLfsr {
            size,
            state: seed,
            taps,
        };

        Self {
            lookup: PositionLookup::new(lfsr.clone()),
            lfsr,
            position: Some(0),
            valid_bits: size,
        }
    }

    /// Process a single bit in forwards direction.
    ///
    /// If the positions before and after inserting the bit are not consecutive, the bitstream
    /// is marked as invalid. Processing more bits will let the bitstream become valid again.
    pub fn process_bit(&mut self, bit: u32) {
        let state = bits::insert_msb(self.lfsr.size, self.lfsr.state, bit);
        let next_position = self
            .position
            .map(|position| position + 1)
            .filter(|&position| position < self.lookup.period() && state == self.lfsr.next_state());
        self.update(state, next_position);
    }

    /// Process a single bit in backwards direction.
    ///
    /// If the positions before and after inserting the bit are not consecutive, the bitstream
    /// is marked as invalid. Processing more bits will let the bitstream become valid again.
    pub fn process_bit_backward(&mut self, bit: u32) {
        let state = bits::insert_lsb(self.lfsr.size, self.lfsr.state, bit);
        let next_position = self
            .position
            .and_then(|position| position.checked_sub(1))
            .filter(|_| state == self.lfsr.previous_state());
        self.update(state, next_position);
    }

    /// Set the state after processing a bit.
    ///
    /// The `next_position` is the position of that state if it directly follows the previous one.
    fn update(&mut self, state: u32, next_position: Option<u32>) {
        // The state 0 has no position, so it can't be told if it is consecutive.
        if self.position.is_some() && next_position.is_none() && state != 0 {
            // Discard all previously processed bits
            self.valid_bits = 0;
        }
        self.valid_bits += 1;
        self.lfsr.state = state;
        // Looking up the position is slow, so only do that if it isn't known already.
        self.position = next_position.or_else(|| self.lookup_position());
    }

    /// Look up the position of the current state if the bitstream is valid.
    fn lookup_position(&self) -> Option<u32> {
        self.is_valid()
            .then(|| self.lookup.position(self.lfsr.state))
            .flatten()
    }

    /// Returns `true` if the position is considered valid.
    pub fn is_valid(&self) -> bool {
        self.valid_bits >= self.lfsr.size
    }

    /// Returns the current state of the bitstream
    pub fn state(&self) -> u32 {
        self.lfsr.state
    }

    pub fn set_state(&mut self, state: u32) {
        self.lfsr.state = state;
        self.position = self.lookup_position();
    }

    /// Retrieve the Position from the current bitstream.
    ///
    /// Returns None if the bitstream is considered invalid.
    pub fn position(&self) -> Option<u32> {
        self.position
    }
}

#[cfg(test)]
mod test {
    use super::Bitstream;
    use crate::{SERATO_CONTROL_CD_1_0_0, bits, lfsr::FibonacciLfsr};
    use std::collections::HashMap;

    /// Straightforward implementation that stores the positions of all states.
    struct ReferenceBitstream {
        positions: HashMap<u32, u32>,
        size: usize,
        state: u32,
        valid_bits: usize,
    }

    impl ReferenceBitstream {
        fn new(size: usize, seed: u32, taps: u32) -> Self {
            let mut lfsr = FibonacciLfsr {
                size,
                state: seed,
                taps,
            };
            let mut positions = HashMap::new();
            for position in 0..bits::mask(size) {
                assert_eq!(positions.insert(lfsr.state, position), None);
                lfsr.advance();
            }
            Self {
                positions,
                size,
                state: seed,
                valid_bits: size,
            }
        }

        fn position(&self) -> Option<u32> {
            (self.valid_bits >= self.size)
                .then(|| self.positions.get(&self.state).copied())
                .flatten()
        }

        fn process(&mut self, bit: u32, backward: bool) {
            let previous = self.position();
            self.state = if backward {
                bits::insert_lsb(self.size, self.state, bit)
            } else {
                bits::insert_msb(self.size, self.state, bit)
            };
            if let (Some(previous), Some(next)) = (previous, self.position()) {
                let is_consecutive = if backward {
                    previous == next + 1
                } else {
                    previous + 1 == next
                };
                if !is_consecutive {
                    self.valid_bits = 0;
                }
            }
            self.valid_bits += 1;
        }
    }

    /// Process pseudo-random bits and check that the result is the same as for the reference.
    fn test_against_reference(size: usize, seed: u32, taps: u32, num_bits: usize) {
        let mut bitstream = Bitstream::new(size, seed, taps);
        let mut reference = ReferenceBitstream::new(size, seed, taps);
        let mut random = 0x2545_F491u32;
        let mut backward = false;
        for _ in 0..num_bits {
            // Xorshift
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;

            // Sometimes change the direction, jump to another state or misread a bit
            if random.is_multiple_of(101) {
                backward = !backward;
            }
            if random.is_multiple_of(499) {
                let state = (random >> 8) & bits::mask(size);
                bitstream.set_state(state);
                reference.state = state;
            }
            let lfsr = FibonacciLfsr {
                size,
                state: reference.state,
                taps,
            };
            let expected_bit = if backward {
                lfsr.previous_state() & 1
            } else {
                lfsr.next_state() >> (size - 1)
            };
            let bit = expected_bit ^ u32::from(random.is_multiple_of(97));

            if backward {
                bitstream.process_bit_backward(bit);
            } else {
                bitstream.process_bit(bit);
            }
            reference.process(bit, backward);

            assert_eq!(bitstream.state(), reference.state);
            assert_eq!(bitstream.valid_bits, reference.valid_bits);
            assert_eq!(bitstream.position(), reference.position());
        }
    }

    #[test]
    fn test_against_reference_small() {
        // The sequences are short, so this also covers both of their ends and the state 0
        test_against_reference(5, 0b00001, 0b00101, 200_000);
        test_against_reference(8, 0b00000001, 0b00011101, 200_000);
        test_against_reference(12, 1, 0b000100000111, 200_000);
    }

    #[test]
    fn test_against_reference_serato_control_cd_1_0_0() {
        let format = SERATO_CONTROL_CD_1_0_0;
        test_against_reference(format.size, format.seed, format.taps, 100_000);
    }

    #[test]
    fn test_lookup_table() {
        let mut timecode = Bitstream::new(8, 0b00000001, 0b00011101);
        assert_eq!(timecode.position(), Some(0));
        assert_eq!(timecode.valid_bits, 8);

        // old state:  0b00000001
        // taps:       0b00011101
        // next input: 0b00000001.count_ones() mod 2 = 1
        timecode.process_bit(1);
        // new state:  0b10000000

        assert_eq!(timecode.position(), Some(1));
        assert_eq!(timecode.valid_bits, 9);

        // old state:  0b10000000
        // taps:       0b00011101
        // next input: 0b00000000.count_ones() mod 2 = 0
        timecode.process_bit(0);
        // new state:  0b01000000

        assert_eq!(timecode.position(), Some(2));
        assert_eq!(timecode.valid_bits, 10);

        // old state:  0b01000000
        // taps:       0b00011101
        // next input: 0b00000000.count_ones() mod 2 = 0
        timecode.process_bit(0);
        // new state:  0b00100000

        assert_eq!(timecode.position(), Some(3));
        assert_eq!(timecode.valid_bits, 11);

        // old state:  0b00100000
        // taps:       0b00011101
        // next input: 0b00000000.count_ones() mod 2 = 0
        timecode.process_bit(0);
        // new state:  0b00011000

        assert_eq!(timecode.position(), Some(4));
        assert_eq!(timecode.valid_bits, 12);

        // old state:  0b00010000
        // taps:       0b00011101
        // next input: 0b00010000.count_ones() mod 2 = 1
        //
        // Here, we simulate skipping, resulting in an invalid bitstream until at least 8 bits were
        // processed. Hence, we push 0 even though the next bit is expected to be 0.
        timecode.process_bit(0);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 1);

        timecode.process_bit(0);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 2);

        timecode.process_bit(1);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 3);

        timecode.process_bit(1);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 4);

        timecode.process_bit(0);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 5);

        timecode.process_bit(0);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 6);

        timecode.process_bit(1);
        assert_eq!(timecode.position(), None);
        assert_eq!(timecode.valid_bits, 7);

        timecode.process_bit(1);

        // At this point, 8 consecutive bits were processed, so bitstream is valid again
        assert_eq!(timecode.state(), 0b11001100);
        assert_eq!(timecode.position(), Some(182));
        assert_eq!(timecode.valid_bits, 8);

        // old state:  0b11001100
        // taps:       0b00011101
        // next input: 0b00001100.count_ones() mod 2 = 0
        timecode.process_bit(0);
        // new state:  0b01100110

        assert_eq!(timecode.position(), Some(183));
        assert_eq!(timecode.valid_bits, 9);

        // old state:  0b01100110
        // taps:       0b00011101
        // next input: 0b00000100.count_ones() mod 2 = 1
        timecode.process_bit(1);
        // new state:  0b10110011

        assert_eq!(timecode.position(), Some(184));
        assert_eq!(timecode.valid_bits, 10);

        // old state:  0b10110011
        // taps:       0b00011101
        // next input: 0b00010001.count_ones() mod 2 = 0
        timecode.process_bit(0);
        // new state:  0b01011001

        assert_eq!(timecode.position(), Some(185));
        assert_eq!(timecode.valid_bits, 11);

        timecode.process_bit_backward(1);
        assert_eq!(timecode.position(), Some(184));
        assert_eq!(timecode.valid_bits, 12);

        timecode.process_bit_backward(0);
        assert_eq!(timecode.position(), Some(183));
        assert_eq!(timecode.valid_bits, 13);

        timecode.process_bit(1);
        assert_eq!(timecode.position(), Some(184));
        assert_eq!(timecode.valid_bits, 14);
    }

    #[test]
    fn test_exactly_1_bit_produces_consecutive_positions() {
        // At any point in time, you can either process a 1 or a 0.
        //
        // Let a be the position before processing bit x and b be the position after processing
        // bit x. Then a and b should be consecutive positions for exactly one x ∈ {0, 1}.

        // Process bit 0 and check if positions are consecutive
        let mut timecode0 = Bitstream::new(8, 0b11110000, 0b00011101);
        let position0_a = timecode0.position();
        timecode0.process_bit(0);
        let position0_b = timecode0.position();
        let consecutive0 = if let (Some(a), Some(b)) = (position0_a, position0_b) {
            a + 1 == b
        } else {
            false
        };

        // Now do the same for bit 1
        let mut timecode1 = Bitstream::new(8, 0b11110000, 0b00011101);
        let position1_a = timecode1.position();
        timecode1.process_bit(1);
        let position1_b = timecode1.position();
        let consecutive1 = if let (Some(a), Some(b)) = (position1_a, position1_b) {
            a + 1 == b
        } else {
            false
        };

        assert_ne!(consecutive0, consecutive1);
    }
}
