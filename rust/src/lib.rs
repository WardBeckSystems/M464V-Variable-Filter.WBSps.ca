// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V Variable Filter's DSP, and the filter sections the other Ward-Beck DSP modules build on.
//!
//! - [`biquad`]: second-order sections in f64, their response, a cascade over planar audio that never allocates
//! - [`proto`]: the analogue prototypes (Butterworth, Bessel, Linkwitz-Riley, orders 1 … 8) and their digital sections
//! - [`matched`]: sections whose magnitude is the prototype's up to Nyquist (no bilinear cramping)
//! - [`rbj`]: bell, shelves, notch and band pass (the M462 family's `eq.rs` sections)
//! - [`VariableFilter`]: the M464V itself (HP / LP / BP / notch / all-pass, 6 … 48 dB/oct, 10 Hz … 22 kHz)
//! - [`M464V`]: the same as an insert, settings and meters as JSON
//!
//! Used by: Ward-Beck-Plugin-Core `inserts/src/m464v.rs` (the M464V insert of the Tap's racks), the Parametric EQ
//! (M462P), Graphic EQ (M402G) and Crossover (M418) modules.

pub mod biquad;
mod filter;
mod insert;
pub mod matched;
pub mod proto;
pub mod rbj;

pub use insert::M464V;
pub use filter::{Response, Settings, VariableFilter, MAX_SECTIONS, THIRD_OCTAVES};
pub use proto::Family;
