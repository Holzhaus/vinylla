// Copyright (c) 2026 Jan Holthuis <holthuis.jan@gmail.com> et al.
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

// Only the tests need the standard library.
#![cfg_attr(not(test), no_std)]
// FIXME: Enable missing_docs
//#![deny(missing_docs)]
#![warn(clippy::std_instead_of_core)]
#![warn(missing_debug_implementations)]
#![warn(rustdoc::broken_intra_doc_links)]
#![cfg_attr(test, deny(warnings))]

mod bits;
mod bitstream;
mod format;
mod generator;
mod lfsr;
mod lookup;
mod pitch;
mod timecode;
mod util;
mod visualizer;

pub use format::SERATO_CONTROL_CD_1_0_0;
pub use generator::TimecodeAudioGenerator;
pub use timecode::Timecode;
pub use visualizer::Visualizer;
