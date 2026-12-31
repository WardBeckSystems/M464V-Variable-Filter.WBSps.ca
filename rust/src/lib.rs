// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V Variable Filter's DSP (Digital Signal Processing). Its sections (`biquad`, `prototype` the prototypes,
//! `matched`, `rbj`) are Ward-Beck-Plugin-Core's `wbs-filter-design` (moved there 2026-12-13: no module repository
//! imports another), exported again here.
//!
//! - [`VariableFilter`]: the M464V itself (HP / LP / BP / notch / all-pass, 6 … 48 decibels an octave, 10 hertz … 22 kilohertz)
//! - [`M464V`]: the same as an insert, settings and meters as JSON (JavaScript Object Notation)
//!
//! Used by: Ward-Beck-Plugin-Core `inserts` (the M464V insert of the Tap's racks).

mod filter;
mod insert;
pub use wbs_filter_design::{biquad, matched, prototype, rbj, THIRD_OCTAVES};

pub use insert::M464V;
pub use filter::{Response, Settings, VariableFilter, MOST_SECTIONS};
pub use prototype::Family;
