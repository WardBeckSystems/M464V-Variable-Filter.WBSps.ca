// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Cuts the rumble below 80 hertz with the M464V Variable Filter.

use serde_json::json;
use wbs_variable_filter::M464V;

fn main() {
    let mut filter = M464V::new();
    // type: "hp", "lp", "bp", "notch" or "ap"; family: "bw", "bes" or "lr"; slope in decibels an octave
    filter.set(json!({"type": "hp", "family": "bw", "slope": 24, "hz": 80.0}).as_object().unwrap()).unwrap();
    let (mut left, mut right) = (vec![0.5_f32; 48_000], vec![0.5_f32; 48_000]);
    filter.process(48_000, &mut [&mut left, &mut right]);
    println!("at 80 Hz {:.2} dB, at 1 kHz {:.2} dB", filter.filter.response_decibels(80.0), filter.filter.response_decibels(1000.0));
    assert!(left[47_999].abs() < 0.001, "the steady level is gone");
}
