// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V as an insert: its settings and meters as JSON, the shape Ward-Beck-Plugin-Core's `repo_modules.rs`
//! hands on to the Tap's racks (`/api/racks`) and the XTM.
//!
//! ```text
//! insert   true | false        the IN key (out: straight through)
//! type     "hp" "lp" "bp" "notch" "ap"
//! family   "bw" (Butterworth) "bes" (Bessel) "lr" (Linkwitz-Riley)
//! slope    6 … 48 dB/oct, steps of 6 (a Linkwitz-Riley runs the next even order: 18 → 24)
//! hz       10 … 22000, the corner or the centre
//! width    0.05 … 4 octaves (BP / notch)
//! ```
//! Meters: `lamp` (IN), `order` (the poles running, 0 while out).

use crate::proto::Family;
use crate::{Response, VariableFilter};
use serde_json::{json, Map, Value};

/// The M464V insert. Why: the Tap runs it on any flow, 1 … 64 channels.
pub struct M464V {
    /// IN: false is straight through.
    pub on: bool,
    /// The filter that runs while IN.
    pub filter: VariableFilter,
}

impl Default for M464V {
    fn default() -> Self {
        M464V::new()
    }
}

/// Reads number `k` inside `lo` … `hi`. Why: every control is checked against the panel's range.
fn num(k: &str, v: &Value, lo: f64, hi: f64) -> Result<f64, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
    if (lo..=hi).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{k} must be {lo} … {hi}"))
    }
}

impl M464V {
    /// Makes the insert IN, at its default (HP Butterworth 24 dB/oct, 80 Hz). Why: put on a flow, it cuts rumble.
    pub fn new() -> M464V {
        M464V { on: true, filter: VariableFilter::default() }
    }

    /// Runs planar audio in place (nothing while out). Why: the Dsp trait's process.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if self.on {
            self.filter.process(sample_rate, chans);
        }
    }

    /// Gives the settings as JSON. Why: the face draws from them, racks.json keeps them.
    pub fn settings(&self) -> Value {
        let s = self.filter.settings();
        json!({"insert": self.on, "type": s.response.word(), "family": s.family.word(), "slope": s.slope_db, "hz": s.hz, "width": s.width_oct})
    }

    /// Changes any controls; nothing changes when one is wrong. Why: the API's {settings: {...}}.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut s = self.filter.settings();
        let mut on = self.on;
        for (k, v) in c {
            match k.as_str() {
                "insert" => on = v.as_bool().ok_or("insert must be true or false")?,
                "type" => s.response = v.as_str().and_then(Response::from_word).ok_or("type must be hp, lp, bp, notch or ap")?,
                "family" => s.family = v.as_str().and_then(Family::from_word).ok_or("family must be bw, bes or lr")?,
                "slope" => s.slope_db = num(k, v, 6.0, 48.0)?.round() as u32,
                "hz" => s.hz = num(k, v, 10.0, 22000.0)?,
                "width" => s.width_oct = num(k, v, 0.05, 4.0)?,
                _ => return Err(format!("M464V has no control '{k}'")),
            }
        }
        self.on = on;
        self.filter.set(s);
        Ok(())
    }

    /// Gives the meters: `lamp` (IN lit), `order` (the poles running, 0 while out). Why: the face's IN lamp; the
    /// order says what a slope became (a Linkwitz-Riley 18 runs 4).
    pub fn meters(&self) -> Value {
        let s = self.filter.settings();
        let order = match s.response {
            Response::BandPass => s.slope_db / 6 * 2,
            Response::Notch => s.slope_db.div_ceil(12) * 2,
            _ => s.family.order(s.slope_db) as u32,
        };
        json!({"lamp": self.on, "order": if self.on { order } else { 0 }})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut m = M464V::new();
        let c = json!({"type": "lp", "family": "lr", "slope": 36, "hz": 2500.0, "insert": false});
        m.set(c.as_object().unwrap()).unwrap();
        assert_eq!(m.settings(), json!({"insert": false, "type": "lp", "family": "lr", "slope": 36, "hz": 2500.0, "width": 1.0}));
        assert!(m.set(json!({"hz": 5.0, "type": "bp"}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["type"], "lp", "nothing changed by a wrong set");
        assert!(m.set(json!({"q": 1}).as_object().unwrap()).is_err());
        assert_eq!(m.meters()["order"], 0);
    }

    #[test]
    fn out_is_straight_through() {
        let mut m = M464V::new();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut a = vec![0.25f32; 256];
        m.process(48000, &mut [&mut a]);
        assert!(a.iter().all(|x| *x == 0.25));
    }
}
