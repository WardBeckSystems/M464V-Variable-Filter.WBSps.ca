// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M464V Variable Filter: one filter, five responses.
//!
//!   HP / LP     the family's prototype (Butterworth, Bessel, Linkwitz-Riley), 6 … 48 decibels an octave, corner 10 hertz … 22 kilohertz
//!   BP          resonant band pass sections at the centre, WIDTH in octaves; each section 6 decibels an octave on the skirts
//!               (6 … 48 decibels an octave: 1 … 8 sections), 0 decibels at the centre
//!   NOTCH       notch sections at the centre, WIDTH in octaves; 12 decibels an octave a section (1 … 4): deeper and wider
//!   ALL-PASS    the family's poles over their mirror: flat, the phase turned (a speaker lined up with another)
//!
//! Why: the M464 has eleven fixed corners at one slope; a field microphone's rumble, a sub zone, a whine and a speaker's
//! phase need any corner, any slope (DSP (Digital Signal Processing) audit 2026-12-13, issue #124).

use crate::biquad::{self, Cascade, Coefficients};
use crate::prototype::{self, Family, Kind};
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
    /// The short name the API (Application Programming Interface) and the face use. Why: settings are JSON
    /// (JavaScript Object Notation) words.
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
    pub fn from_word(word: &str) -> Option<Response> {
        match word {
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
    /// high pass, low pass, band pass, notch or all-pass
    pub response: Response,
    /// Butterworth, Bessel or Linkwitz-Riley (the ALIGN knob)
    pub family: Family,
    /// 6 … 48 decibels an octave in steps of 6
    pub slope_decibels: u32,
    /// the corner (HP / LP / all-pass) or the centre (BP / notch), 10 hertz … 22 kilohertz
    pub frequency_hertz: f64,
    /// the width of a BP / notch section between its −3 decibel points, 0.05 … 4 octaves
    pub width_octaves: f64,
}

impl Default for Settings {
    /// A rumble cut: high pass, Butterworth, 24 decibels an octave at 80 hertz. Why: the first job on a field microphone.
    fn default() -> Self {
        Settings { response: Response::HighPass, family: Family::Butterworth, slope_decibels: 24, frequency_hertz: 80.0, width_octaves: 1.0 }
    }
}

/// The most sections a design takes (a band pass at 48 decibels an octave). Why: the cascade's room is taken once.
pub const MOST_SECTIONS: usize = 8;

impl Settings {
    /// Gives the settings inside their ranges: slope a multiple of 6 in 6 … 48, corner 10 hertz … 22 kilohertz, width
    /// 0.05 … 4 octaves. Why: the API may send anything in range; the design needs whole steps.
    pub fn clamped(mut self) -> Settings {
        self.slope_decibels = ((self.slope_decibels.clamp(6, 48) + 3) / 6) * 6;
        self.frequency_hertz = self.frequency_hertz.clamp(10.0, 22000.0);
        self.width_octaves = self.width_octaves.clamp(0.05, 4.0);
        self
    }

    /// Gives the number of sections a BP or notch runs at this slope. Why: the slope means the skirts there.
    fn stacks(&self) -> usize {
        match self.response {
            Response::BandPass => (self.slope_decibels as usize / 6).clamp(1, 8),
            Response::Notch => (self.slope_decibels as usize).div_ceil(12).clamp(1, 4),
            _ => 1,
        }
    }

    /// Gives the digital sections at `rate`. Why: the filter and the face's curve run the same design.
    pub fn design(&self, rate: f64) -> Vec<Coefficients> {
        let settings = self.clamped();
        let order = settings.family.order(settings.slope_decibels);
        match settings.response {
            Response::HighPass => prototype::design_matched(settings.family, order, Kind::HighPass, settings.frequency_hertz, rate),
            Response::LowPass => prototype::design_matched(settings.family, order, Kind::LowPass, settings.frequency_hertz, rate),
            Response::AllPass => prototype::design(settings.family, order, Kind::AllPass, settings.frequency_hertz, rate),
            Response::BandPass | Response::Notch => {
                let shape = if settings.response == Response::Notch { Shape::Notch } else { Shape::BandPass };
                vec![rbj::section_matched(shape, settings.frequency_hertz, rbj::quality_of_width(settings.width_octaves), 0.0, rate); settings.stacks()]
            }
        }
    }

    /// Gives the analogue prototype's magnitude at `frequency_hertz`, in decibels (no warping). Why: the known answer
    /// of the tests (and the curve a face draws when it has no rate).
    pub fn analogue_decibels(&self, frequency_hertz: f64) -> f64 {
        let settings = self.clamped();
        let order = settings.family.order(settings.slope_decibels);
        let normalised_frequency = frequency_hertz / settings.frequency_hertz;
        let quality = rbj::quality_of_width(settings.width_octaves);
        match settings.response {
            Response::LowPass => prototype::lowpass_decibels(settings.family, order, normalised_frequency),
            Response::HighPass => prototype::lowpass_decibels(settings.family, order, 1.0 / normalised_frequency),
            Response::AllPass => 0.0,
            Response::BandPass => settings.stacks() as f64 * rbj::analogue_decibels(Shape::BandPass, normalised_frequency, quality, 0.0),
            Response::Notch => settings.stacks() as f64 * rbj::analogue_decibels(Shape::Notch, normalised_frequency, quality, 0.0),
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
        VariableFilter { settings: settings.clamped(), rate: 0, cascade: Cascade::new(MOST_SECTIONS) }
    }

    /// Gives the settings that run now. Why: the insert reads them back as JSON.
    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// Takes new settings; the design follows at once if the rate is known. Why: a knob turned while audio runs.
    pub fn set(&mut self, settings: Settings) {
        let settings = settings.clamped();
        if settings == self.settings {
            return;
        }
        let order_changed = settings.response != self.settings.response
            || settings.family != self.settings.family
            || settings.slope_decibels != self.settings.slope_decibels;
        self.settings = settings;
        if order_changed {
            // a different set of sections: start from rest, not from another design's state
            self.cascade.reset();
        }
        if self.rate > 0 {
            self.cascade.set(&settings.design(self.rate as f64));
        }
    }

    /// Runs planar audio in place. It designs (allocates) only when the rate changes, before the first block.
    pub fn process(&mut self, rate: u32, channels: &mut [&mut [f32]]) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.cascade.reset();
            self.cascade.set(&self.settings.design(rate as f64));
        }
        self.cascade.process(channels);
    }

    /// Gives the magnitude of the running design at `frequency_hertz`, in decibels (0 before the first block). Why:
    /// tests and meters.
    pub fn response_decibels(&self, frequency_hertz: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        biquad::decibels(self.cascade.sections(), frequency_hertz, self.rate as f64)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::THIRD_OCTAVES;
    use crate::prototype::warped;
    use crate::rbj::Shape;

    const FAMILIES: [Family; 3] = [Family::Butterworth, Family::Bessel, Family::LinkwitzRiley];

    /// Every family and slope, as HP / LP / BP / notch, at corners across the band.
    fn every() -> Vec<Settings> {
        let mut every_setting = Vec::new();
        for response in [Response::HighPass, Response::LowPass, Response::BandPass, Response::Notch] {
            for family in FAMILIES {
                for slope_decibels in (6..=48).step_by(6) {
                    for frequency_hertz in [31.5, 100.0, 1000.0, 4000.0, 12500.0] {
                        every_setting.push(Settings { response, family, slope_decibels, frequency_hertz, width_octaves: 1.0 });
                    }
                }
            }
        }
        every_setting
    }

    /// The bilinear design of `settings` (the prototype's sections as the crossover runs them). Why: the exact test.
    fn bilinear(settings: &Settings, rate: f64) -> Vec<Coefficients> {
        let order = settings.family.order(settings.slope_decibels);
        let quality = rbj::quality_of_width(settings.width_octaves);
        match settings.response {
            Response::HighPass => prototype::design(settings.family, order, Kind::HighPass, settings.frequency_hertz, rate),
            Response::LowPass => prototype::design(settings.family, order, Kind::LowPass, settings.frequency_hertz, rate),
            Response::Notch => vec![rbj::section(Shape::Notch, settings.frequency_hertz, quality, 0.0, rate); settings.stacks()],
            _ => vec![rbj::section(Shape::BandPass, settings.frequency_hertz, quality, 0.0, rate); settings.stacks()],
        }
    }

    #[test]
    fn the_bilinear_sections_are_the_prototype_exactly_at_the_warped_frequency() {
        // the bilinear design pre-warped at its corner IS the prototype, frequency-warped: 0.001 decibels at the 31
        // third-octave points, at 44.1, 48 and 96 kilohertz, every family, slope and corner (12.5 kilohertz included)
        for rate in [44100.0, 48000.0, 96000.0] {
            for settings in every() {
                let sections = bilinear(&settings, rate);
                for point_hertz in THIRD_OCTAVES.iter().copied().filter(|point_hertz| *point_hertz < 0.49 * rate) {
                    let want = settings.analogue_decibels(warped(point_hertz, settings.frequency_hertz, rate));
                    if want < -120.0 {
                        continue;
                    }
                    let got = biquad::decibels(&sections, point_hertz, rate);
                    assert!((got - want).abs() < 1e-3, "{settings:?} @ {rate}: {point_hertz} Hz {got:.4} vs {want:.4}");
                }
            }
        }
    }

    #[test]
    fn golden_31_points_within_half_a_decibel_of_the_analogue_prototype() {
        // The issue's known answer (#124): the magnitude at the 31 third-octave points within 0.5 decibels of the
        // analogue prototype (no warping), for each family and slope, at the Tap's 48 kilohertz. The running design
        // is magnitude-matched (matched.rs), so this holds:
        //   HP / LP   every family and slope, corners on every third-octave 20 hertz … 4 kilohertz, every point up
        //             to 12.5 kilohertz down to −20 decibels below the passband
        //   BP / notch centres 20 hertz … 2 kilohertz, points up to 12.5 kilohertz down to −12 decibels
        // Higher (a corner near Nyquist, the deep skirts at 16 … 20 kilohertz) a second-order section cannot follow
        // its prototype to 0.5 decibels; the worst is listed in TEST.md.
        let rate = 48000.0;
        let mut checked = 0;
        for response in [Response::HighPass, Response::LowPass, Response::BandPass, Response::Notch] {
            let (top, floor) = if matches!(response, Response::HighPass | Response::LowPass) { (4000.0, -20.0) } else { (2000.0, -12.0) };
            for family in FAMILIES {
                for slope_decibels in (6..=48).step_by(6) {
                    for frequency_hertz in THIRD_OCTAVES.iter().copied().filter(|corner_hertz| *corner_hertz <= top) {
                        let settings = Settings { response, family, slope_decibels, frequency_hertz, width_octaves: 1.0 };
                        let sections = settings.design(rate);
                        for point_hertz in THIRD_OCTAVES.iter().copied().filter(|point_hertz| *point_hertz <= 12500.0) {
                            let want = settings.analogue_decibels(point_hertz);
                            if want < floor {
                                continue;
                            }
                            let got = biquad::decibels(&sections, point_hertz, rate);
                            assert!((got - want).abs() < 0.5, "{settings:?}: {point_hertz} Hz {got:.3} vs {want:.3}");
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
                for slope_decibels in (6..=48).step_by(6) {
                    let settings = Settings { response: Response::AllPass, family, slope_decibels, frequency_hertz: 1000.0, width_octaves: 1.0 };
                    let sections = settings.design(rate);
                    for point_hertz in THIRD_OCTAVES {
                        assert!(biquad::decibels(&sections, point_hertz, rate).abs() < 0.01, "{settings:?} at {point_hertz}");
                    }
                    // a number of poles: that many times 90° at the corner for a Butterworth
                    if family == Family::Butterworth {
                        let (real, imaginary) = biquad::response(&sections, 1000.0, rate);
                        let order = family.order(slope_decibels) as f64;
                        let turn = -imaginary.atan2(real).to_degrees();
                        let want = (order * 90.0 + 180.0).rem_euclid(360.0) - 180.0;
                        let difference = (turn - want + 540.0).rem_euclid(360.0) - 180.0;
                        assert!(difference.abs() < 0.01, "order {order}: {turn} vs {want}");
                    }
                }
            }
        }
    }

    #[test]
    fn audio_through_the_filter_matches_the_design() {
        // a 48 decibels an octave Bessel high pass at 200 hertz; a 400 hertz sine through the running filter reads
        // what the design says
        let mut filter = VariableFilter::new(Settings { response: Response::HighPass, family: Family::Bessel, slope_decibels: 48, frequency_hertz: 200.0, width_octaves: 1.0 });
        let rate = 48000u32;
        let frequency_hertz = 400.0;
        let mut left: Vec<f32> = (0..48000)
            .map(|sample_index| (std::f64::consts::TAU * frequency_hertz * sample_index as f64 / rate as f64).sin() as f32)
            .collect();
        let mut right = left.clone();
        filter.process(rate, &mut [&mut left, &mut right]);
        let peak = left[24000..].iter().fold(0f32, |highest, sample| highest.max(sample.abs()));
        assert!((20.0 * (peak as f64).log10() - filter.response_decibels(frequency_hertz)).abs() < 0.05);
        assert_eq!(left, right);
    }

    #[test]
    fn a_10_hertz_cut_at_48_decibels_per_octave_is_stable_and_clean() {
        let mut filter = VariableFilter::new(Settings { response: Response::HighPass, family: Family::Butterworth, slope_decibels: 48, frequency_hertz: 10.0, width_octaves: 1.0 });
        let rate = 48000u32;
        // 1 kilohertz passes at 0 decibels; a DC (direct current) offset is gone
        let mut audio: Vec<f32> = (0..96000)
            .map(|sample_index| 0.5 + 0.25 * (std::f64::consts::TAU * 1000.0 * sample_index as f64 / rate as f64).sin() as f32)
            .collect();
        filter.process(rate, &mut [&mut audio]);
        let tail = &audio[72000..];
        let mean = tail.iter().map(|sample| *sample as f64).sum::<f64>() / tail.len() as f64;
        let peak = tail.iter().fold(0f32, |highest, sample| highest.max(sample.abs()));
        assert!(mean.abs() < 1e-4, "DC left {mean}");
        assert!((peak - 0.25).abs() < 0.002, "1 kHz {peak}");
    }

    #[test]
    fn settings_snap_into_range() {
        let settings = Settings { response: Response::LowPass, family: Family::LinkwitzRiley, slope_decibels: 20, frequency_hertz: 5.0, width_octaves: 9.0 }.clamped();
        assert_eq!((settings.slope_decibels, settings.frequency_hertz, settings.width_octaves), (18, 10.0, 4.0));
        assert_eq!(settings.design(48000.0).len(), 2); // Linkwitz-Riley 18 decibels becomes the fourth order: two sections
        let band_pass = Settings { response: Response::BandPass, slope_decibels: 48, ..Settings::default() };
        assert_eq!(band_pass.design(48000.0).len(), MOST_SECTIONS);
    }
}
