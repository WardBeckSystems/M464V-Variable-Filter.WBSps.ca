// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V Variable Filter: one filter, five responses.
//!
//!   HP / LP     the family's prototype (Butterworth, Bessel, Linkwitz-Riley), 6 … 48 dB/oct, corner 10 Hz … 22 kHz
//!   BP          resonant band pass sections at the centre, WIDTH in octaves; each section 6 dB/oct on the skirts
//!               (6 … 48 dB/oct: 1 … 8 sections), 0 dB at the centre
//!   NOTCH       notch sections at the centre, WIDTH in octaves; 12 dB/oct a section (1 … 4): deeper and wider
//!   ALL-PASS    the family's poles over their mirror: flat, the phase turned (a speaker lined up with another)
//!
//! Why: the M464 has eleven fixed corners at one slope; a field mic's rumble, a sub zone, a whine and a speaker's
//! phase need any corner, any slope (DSP audit 2026-12-13, issue #124).

use crate::biquad::{self, Cascade, Coef};
use crate::proto::{self, Family, Kind};
use crate::rbj::{self, Shape};

/// The response of the filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    HighPass,
    LowPass,
    BandPass,
    Notch,
    AllPass,
}

impl Response {
    /// The short name the API and the face use. Why: settings are JSON words.
    pub fn word(self) -> &'static str {
        match self {
            Response::HighPass => "hp",
            Response::LowPass => "lp",
            Response::BandPass => "bp",
            Response::Notch => "notch",
            Response::AllPass => "ap",
        }
    }
    /// Reads a short name. Why: the inverse of [`Response::word`].
    pub fn from_word(w: &str) -> Option<Response> {
        match w {
            "hp" => Some(Response::HighPass),
            "lp" => Some(Response::LowPass),
            "bp" => Some(Response::BandPass),
            "notch" => Some(Response::Notch),
            "ap" => Some(Response::AllPass),
            _ => None,
        }
    }
}

/// The controls of the filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub response: Response,
    pub family: Family,
    /// 6 … 48 dB/oct in steps of 6
    pub slope_db: u32,
    /// the corner (HP / LP / all-pass) or the centre (BP / notch), 10 Hz … 22 kHz
    pub hz: f64,
    /// the width of a BP / notch section between its −3 dB points, 0.05 … 4 octaves
    pub width_oct: f64,
}

impl Default for Settings {
    /// A rumble cut: high pass, Butterworth, 24 dB/oct at 80 Hz. Why: the first job on a field mic.
    fn default() -> Self {
        Settings { response: Response::HighPass, family: Family::Butterworth, slope_db: 24, hz: 80.0, width_oct: 1.0 }
    }
}

/// The most sections a design takes (a band pass at 48 dB/oct). Why: the cascade's room is taken once.
pub const MAX_SECTIONS: usize = 8;

impl Settings {
    /// Gives the settings inside their ranges: slope a multiple of 6 in 6 … 48, corner 10 Hz … 22 kHz, width
    /// 0.05 … 4 oct. Why: the API may send anything in range; the design needs whole steps.
    pub fn clamped(mut self) -> Settings {
        self.slope_db = ((self.slope_db.clamp(6, 48) + 3) / 6) * 6;
        self.hz = self.hz.clamp(10.0, 22000.0);
        self.width_oct = self.width_oct.clamp(0.05, 4.0);
        self
    }

    /// Gives the number of sections a BP or notch runs at this slope. Why: the slope means the skirts there.
    fn stacks(&self) -> usize {
        match self.response {
            Response::BandPass => (self.slope_db as usize / 6).clamp(1, 8),
            Response::Notch => (self.slope_db as usize).div_ceil(12).clamp(1, 4),
            _ => 1,
        }
    }

    /// Gives the digital sections at `rate`. Why: the filter and the face's curve run the same design.
    pub fn design(&self, rate: f64) -> Vec<Coef> {
        let s = self.clamped();
        let n = s.family.order(s.slope_db);
        match s.response {
            Response::HighPass => proto::design_matched(s.family, n, Kind::HighPass, s.hz, rate),
            Response::LowPass => proto::design_matched(s.family, n, Kind::LowPass, s.hz, rate),
            Response::AllPass => proto::design(s.family, n, Kind::AllPass, s.hz, rate),
            Response::BandPass | Response::Notch => {
                let shape = if s.response == Response::Notch { Shape::Notch } else { Shape::BandPass };
                vec![rbj::section_matched(shape, s.hz, rbj::q_of_width(s.width_oct), 0.0, rate); s.stacks()]
            }
        }
    }

    /// Gives the analogue prototype's magnitude at `hz`, dB (no warping). Why: the known answer of the tests (and the
    /// curve a face draws when it has no rate).
    pub fn analogue_db(&self, hz: f64) -> f64 {
        let s = self.clamped();
        let n = s.family.order(s.slope_db);
        let w = hz / s.hz;
        match s.response {
            Response::LowPass => proto::lowpass_db(s.family, n, w),
            Response::HighPass => proto::lowpass_db(s.family, n, 1.0 / w),
            Response::AllPass => 0.0,
            Response::BandPass => s.stacks() as f64 * rbj::analogue_db(Shape::BandPass, w, rbj::q_of_width(s.width_oct), 0.0),
            Response::Notch => s.stacks() as f64 * rbj::analogue_db(Shape::Notch, w, rbj::q_of_width(s.width_oct), 0.0),
        }
    }
}

/// The filter over planar audio.
pub struct VariableFilter {
    settings: Settings,
    rate: u32,
    cascade: Cascade,
}

impl Default for VariableFilter {
    fn default() -> Self {
        VariableFilter::new(Settings::default())
    }
}

impl VariableFilter {
    /// Makes a filter; it designs itself at the first block's rate. Why: the inserts do not know the rate until audio.
    pub fn new(settings: Settings) -> VariableFilter {
        VariableFilter { settings: settings.clamped(), rate: 0, cascade: Cascade::new(MAX_SECTIONS) }
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// Takes new settings; the design follows at once if the rate is known. Why: a knob turned while audio runs.
    pub fn set(&mut self, s: Settings) {
        let s = s.clamped();
        if s == self.settings {
            return;
        }
        let order_changed = s.response != self.settings.response || s.family != self.settings.family || s.slope_db != self.settings.slope_db;
        self.settings = s;
        if order_changed {
            // a different set of sections: start from rest, not from another design's state
            self.cascade.reset();
        }
        if self.rate > 0 {
            self.cascade.set(&s.design(self.rate as f64));
        }
    }

    /// Runs planar audio in place. It designs (allocates) only when the rate changes, before the first block.
    pub fn process(&mut self, rate: u32, chans: &mut [&mut [f32]]) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.cascade.reset();
            self.cascade.set(&self.settings.design(rate as f64));
        }
        self.cascade.process(chans);
    }

    /// Gives the magnitude of the running design at `hz`, dB (0 before the first block). Why: tests and meters.
    pub fn response_db(&self, hz: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        biquad::db(self.cascade.coefs(), hz, self.rate as f64)
    }
}

/// The 31 ISO third-octave centres, 20 Hz … 20 kHz. Why: the points of the known-answer tests and the graphic
/// equaliser's bands.
pub const THIRD_OCTAVES: [f64; 31] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0,
    1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0, 8000.0, 10000.0, 12500.0, 16000.0, 20000.0,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::warped;
    use crate::rbj::Shape;

    const FAMILIES: [Family; 3] = [Family::Butterworth, Family::Bessel, Family::LinkwitzRiley];

    /// Every family and slope, as HP / LP / BP / notch, at corners across the band.
    fn every() -> Vec<Settings> {
        let mut v = Vec::new();
        for response in [Response::HighPass, Response::LowPass, Response::BandPass, Response::Notch] {
            for family in FAMILIES {
                for slope_db in (6..=48).step_by(6) {
                    for hz in [31.5, 100.0, 1000.0, 4000.0, 12500.0] {
                        v.push(Settings { response, family, slope_db, hz, width_oct: 1.0 });
                    }
                }
            }
        }
        v
    }

    /// The bilinear design of `s` (the prototype's sections as the crossover runs them). Why: the exact test.
    fn bilinear(s: &Settings, rate: f64) -> Vec<Coef> {
        let n = s.family.order(s.slope_db);
        match s.response {
            Response::HighPass => proto::design(s.family, n, Kind::HighPass, s.hz, rate),
            Response::LowPass => proto::design(s.family, n, Kind::LowPass, s.hz, rate),
            Response::Notch => vec![rbj::section(Shape::Notch, s.hz, rbj::q_of_width(s.width_oct), 0.0, rate); s.stacks()],
            _ => vec![rbj::section(Shape::BandPass, s.hz, rbj::q_of_width(s.width_oct), 0.0, rate); s.stacks()],
        }
    }

    #[test]
    fn the_bilinear_sections_are_the_prototype_exactly_at_the_warped_frequency() {
        // the bilinear design pre-warped at its corner IS the prototype, frequency-warped: 0.001 dB at the 31
        // third-octave points, at 44.1, 48 and 96 kHz, every family, slope and corner (12.5 kHz included)
        for rate in [44100.0, 48000.0, 96000.0] {
            for s in every() {
                let c = bilinear(&s, rate);
                for f in THIRD_OCTAVES.iter().copied().filter(|f| *f < 0.49 * rate) {
                    let want = s.analogue_db(warped(f, s.hz, rate));
                    if want < -120.0 {
                        continue;
                    }
                    let got = biquad::db(&c, f, rate);
                    assert!((got - want).abs() < 1e-3, "{s:?} @ {rate}: {f} Hz {got:.4} vs {want:.4}");
                }
            }
        }
    }

    #[test]
    fn golden_31_points_within_half_a_db_of_the_analogue_prototype() {
        // The issue's known answer (#124): the magnitude at the 31 third-octave points within 0.5 dB of the analogue
        // prototype (no warping), for each family and slope, at the Tap's 48 kHz. The running design is magnitude-
        // matched (matched.rs), so this holds:
        //   HP / LP   every family and slope, corners on every third-octave 20 Hz … 4 kHz, every point up to
        //             12.5 kHz down to −20 dB below the passband
        //   BP / notch centres 20 Hz … 2 kHz, points up to 12.5 kHz down to −12 dB
        // Higher (a corner near Nyquist, the deep skirts at 16 … 20 kHz) a second-order section cannot follow its
        // prototype to 0.5 dB; the worst is listed in TEST.md.
        let rate = 48000.0;
        let mut checked = 0;
        for response in [Response::HighPass, Response::LowPass, Response::BandPass, Response::Notch] {
            let (top, floor) = if matches!(response, Response::HighPass | Response::LowPass) { (4000.0, -20.0) } else { (2000.0, -12.0) };
            for family in FAMILIES {
                for slope_db in (6..=48).step_by(6) {
                    for hz in THIRD_OCTAVES.iter().copied().filter(|h| *h <= top) {
                        let s = Settings { response, family, slope_db, hz, width_oct: 1.0 };
                        let c = s.design(rate);
                        for f in THIRD_OCTAVES.iter().copied().filter(|f| *f <= 12500.0) {
                            let want = s.analogue_db(f);
                            if want < floor {
                                continue;
                            }
                            let got = biquad::db(&c, f, rate);
                            assert!((got - want).abs() < 0.5, "{s:?}: {f} Hz {got:.3} vs {want:.3}");
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 20000, "{checked} points");
    }

    #[test]
    fn the_all_pass_is_flat_and_turns_the_phase() {
        for rate in [48000.0, 96000.0] {
            for family in FAMILIES {
                for slope_db in (6..=48).step_by(6) {
                    let s = Settings { response: Response::AllPass, family, slope_db, hz: 1000.0, width_oct: 1.0 };
                    let c = s.design(rate);
                    for f in THIRD_OCTAVES {
                        assert!(biquad::db(&c, f, rate).abs() < 0.01, "{s:?} at {f}");
                    }
                    // n poles: n × 90° at the corner for a Butterworth
                    if family == Family::Butterworth {
                        let (re, im) = biquad::response(&c, 1000.0, rate);
                        let n = family.order(slope_db) as f64;
                        let turn = -im.atan2(re).to_degrees();
                        let want = (n * 90.0 + 180.0).rem_euclid(360.0) - 180.0;
                        let diff = (turn - want + 540.0).rem_euclid(360.0) - 180.0;
                        assert!(diff.abs() < 0.01, "order {n}: {turn} vs {want}");
                    }
                }
            }
        }
    }

    #[test]
    fn audio_through_the_filter_matches_the_design() {
        // a 48 dB/oct Bessel high pass at 200 Hz; a 400 Hz sine through the running filter reads what the design says
        let mut f = VariableFilter::new(Settings { response: Response::HighPass, family: Family::Bessel, slope_db: 48, hz: 200.0, width_oct: 1.0 });
        let rate = 48000u32;
        let hz = 400.0;
        let mut l: Vec<f32> = (0..48000).map(|i| (std::f64::consts::TAU * hz * i as f64 / rate as f64).sin() as f32).collect();
        let mut r = l.clone();
        f.process(rate, &mut [&mut l, &mut r]);
        let peak = l[24000..].iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!((20.0 * (peak as f64).log10() - f.response_db(hz)).abs() < 0.05);
        assert_eq!(l, r);
    }

    #[test]
    fn a_10_hz_cut_at_48_db_per_octave_is_stable_and_clean() {
        let mut f = VariableFilter::new(Settings { response: Response::HighPass, family: Family::Butterworth, slope_db: 48, hz: 10.0, width_oct: 1.0 });
        let rate = 48000u32;
        // 1 kHz passes at 0 dB; a DC offset is gone
        let mut a: Vec<f32> = (0..96000).map(|i| 0.5 + 0.25 * (std::f64::consts::TAU * 1000.0 * i as f64 / rate as f64).sin() as f32).collect();
        f.process(rate, &mut [&mut a]);
        let tail = &a[72000..];
        let mean = tail.iter().map(|x| *x as f64).sum::<f64>() / tail.len() as f64;
        let peak = tail.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(mean.abs() < 1e-4, "DC left {mean}");
        assert!((peak - 0.25).abs() < 0.002, "1 kHz {peak}");
    }

    #[test]
    fn settings_snap_into_range() {
        let s = Settings { response: Response::LowPass, family: Family::LinkwitzRiley, slope_db: 20, hz: 5.0, width_oct: 9.0 }.clamped();
        assert_eq!((s.slope_db, s.hz, s.width_oct), (18, 10.0, 4.0));
        assert_eq!(s.design(48000.0).len(), 2); // LR 18 dB → LR4: two sections
        let bp = Settings { response: Response::BandPass, slope_db: 48, ..Settings::default() };
        assert_eq!(bp.design(48000.0).len(), MAX_SECTIONS);
    }
}
