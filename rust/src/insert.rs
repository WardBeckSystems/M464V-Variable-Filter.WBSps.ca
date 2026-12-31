// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V as an insert: its settings and meters as JSON (JavaScript Object Notation), the shape
//! Ward-Beck-Plugin-Core's `repo_modules.rs` hands on to the Tap's racks (`/api/racks`) and the XTM (Ward-Beck XTM console).
//!
//! ```text
//! insert   true | false        the IN key (out: straight through)
//! type     "hp" "lp" "bp" "notch" "ap"
//! family   "bw" (Butterworth) "bes" (Bessel) "lr" (Linkwitz-Riley)
//! slope    6 … 48 decibels an octave, steps of 6 (a Linkwitz-Riley runs the next even order: 18 → 24)
//! `hz`     10 … 22000 hertz, the corner or the centre
//! width    0.05 … 4 octaves (BP / notch)
//! ```
//! Meters: `lamp` (IN), `order` (the poles running, 0 while out).

use crate::prototype::Family;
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

/// Reads number `value` of control `key` inside `lowest` … `highest`. Why: every control is checked against the
/// panel's range.
fn number(key: &str, value: &Value, lowest: f64, highest: f64) -> Result<f64, String> {
    let number = value.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
    if (lowest..=highest).contains(&number) {
        Ok(number)
    } else {
        Err(format!("{key} must be {lowest} … {highest}"))
    }
}

impl M464V {
    /// Makes the insert IN, at its default (HP Butterworth 24 decibels an octave, 80 hertz). Why: put on a flow, it cuts rumble.
    pub fn new() -> M464V {
        M464V { on: true, filter: VariableFilter::default() }
    }

    /// Runs planar audio in place (nothing while out). Why: the Dsp trait's process.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if self.on {
            self.filter.process(sample_rate, channels);
        }
    }

    /// Gives the settings as JSON. Why: the face draws from them, racks.json keeps them.
    pub fn settings(&self) -> Value {
        let settings = self.filter.settings();
        json!({
            "insert": self.on,
            "type": settings.response.word(),
            "family": settings.family.word(),
            "slope": settings.slope_decibels,
            "hz": settings.frequency_hertz,
            "width": settings.width_octaves,
        })
    }

    /// Changes any controls; nothing changes when one is wrong. Why: the API (Application Programming Interface)'s
    /// `{settings: {...}}`.
    pub fn set(&mut self, controls: &Map<String, Value>) -> Result<(), String> {
        let mut settings = self.filter.settings();
        let mut on = self.on;
        for (key, value) in controls {
            match key.as_str() {
                "insert" => on = value.as_bool().ok_or("insert must be true or false")?,
                "type" => settings.response = value.as_str().and_then(Response::from_word).ok_or("type must be hp, lp, bp, notch or ap")?,
                "family" => settings.family = value.as_str().and_then(Family::from_word).ok_or("family must be bw, bes or lr")?,
                "slope" => settings.slope_decibels = number(key, value, 6.0, 48.0)?.round() as u32,
                "hz" => settings.frequency_hertz = number(key, value, 10.0, 22000.0)?,
                "width" => settings.width_octaves = number(key, value, 0.05, 4.0)?,
                _ => return Err(format!("M464V has no control '{key}'")),
            }
        }
        self.on = on;
        self.filter.set(settings);
        Ok(())
    }

    /// Gives each meter of `meters` by name, as a number (a flag 0 or 1; no reading: NaN, not a number), without
    /// building JSON (JavaScript Object Notation).
    ///
    /// Why: a plugin reads the meters on its audio thread, which must not allocate (WBSps.ca-Site-building-tools#43).
    pub fn read_meters(&self, visit: &mut dyn FnMut(&'static str, f32)) {
        let settings = self.filter.settings();
        let order = match settings.response {
            Response::BandPass => settings.slope_decibels / 6 * 2,
            Response::Notch => settings.slope_decibels.div_ceil(12) * 2,
            _ => settings.family.order(settings.slope_decibels) as u32,
        };
        visit("lamp", f32::from(u8::from(self.on)));
        visit("order", if self.on { order as f32 } else { 0.0 });
    }

    /// Gives the meters: `lamp` (IN lit), `order` (the poles running, 0 while out). Why: the face's IN lamp; the
    /// order says what a slope became (a Linkwitz-Riley 18 runs 4).
    pub fn meters(&self) -> Value {
        let settings = self.filter.settings();
        let order = match settings.response {
            Response::BandPass => settings.slope_decibels / 6 * 2,
            Response::Notch => settings.slope_decibels.div_ceil(12) * 2,
            _ => settings.family.order(settings.slope_decibels) as u32,
        };
        json!({"lamp": self.on, "order": if self.on { order } else { 0 }})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut insert = M464V::new();
        let controls = json!({"type": "lp", "family": "lr", "slope": 36, "hz": 2500.0, "insert": false});
        insert.set(controls.as_object().unwrap()).unwrap();
        assert_eq!(insert.settings(), json!({"insert": false, "type": "lp", "family": "lr", "slope": 36, "hz": 2500.0, "width": 1.0}));
        assert!(insert.set(json!({"hz": 5.0, "type": "bp"}).as_object().unwrap()).is_err());
        assert_eq!(insert.settings()["type"], "lp", "nothing changed by a wrong set");
        assert!(insert.set(json!({"q": 1}).as_object().unwrap()).is_err());
        assert_eq!(insert.meters()["order"], 0);
    }

    #[test]
    fn out_is_straight_through() {
        let mut insert = M464V::new();
        insert.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut audio = vec![0.25f32; 256];
        insert.process(48000, &mut [&mut audio]);
        assert!(audio.iter().all(|sample| *sample == 0.25));
    }

    /// `read_meters` gives the same names and values as `meters`, before any audio and after a second of it.
    #[test]
    fn read_meters_gives_what_meters_gives() {
        let mut module = M464V::new();
        for round in 0..2 {
            if round == 1 {
                let mut left: Vec<f32> = (0..48_000).map(|sample_index| (sample_index as f32 * 0.13).sin() * 0.5).collect();
                let mut right = left.clone();
                for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    module.process(48_000, &mut [left_block, right_block]);
                }
            }
            let expected = module.meters();
            let mut count = 0;
            module.read_meters(&mut |name, value| {
                count += 1;
                let wanted = match &expected[name] {
                    serde_json::Value::Bool(flag) => f32::from(u8::from(*flag)),
                    serde_json::Value::Null => f32::NAN,
                    number => number.as_f64().expect("a meter is a number or a flag") as f32,
                };
                assert!(value == wanted || (value.is_nan() && wanted.is_nan()), "{name}: {value} is not {wanted}");
            });
            assert_eq!(Some(count), expected.as_object().map(|meters| meters.len()));
        }
    }
}
