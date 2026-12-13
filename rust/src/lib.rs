// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V Variable Filter's DSP. Its sections (biquad, proto, matched, rbj) are Ward-Beck-Plugin-Core's
//! `wbs-filter-design` (moved there 2026-12-13: no module repo imports another), re-exported here.
//!
//! - [`VariableFilter`]: the M464V itself (HP / LP / BP / notch / all-pass, 6 … 48 dB/oct, 10 Hz … 22 kHz)
//! - [`M464V`]: the same as an insert, settings and meters as JSON
//!
//! Used by: Ward-Beck-Plugin-Core `inserts` (the M464V insert of the Tap's racks).

mod filter;
mod insert;
pub use wbs_filter_design::{biquad, matched, proto, rbj, THIRD_OCTAVES};

pub use insert::M464V;
pub use filter::{Response, Settings, VariableFilter, MAX_SECTIONS};
pub use proto::Family;
