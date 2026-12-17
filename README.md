# Variable-Filter.WBSps.ca

The **M464V Variable Filter** of the Ward-Beck XTM (PROCESSING → FILTERS, bucket 4): the M464 High Pass Low Pass Filter
made continuous. Any corner, any slope, five responses, as an insert on any flow (1 … 64 channels) run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of 2026-12-13
(2026\|59), issue [XTM.WBSps.ca#124](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/124) (was FLT-1).

## How to use

| Job | TYPE | ALIGN | dB/oct | FREQ |
|---|---|---|---|---|
| Take the rumble off a microphone | HP | BW | 24 | 80 Hz |
| Keep only the band of a subwoofer | LP | LR | 24 | 100 Hz |
| Take out one whine | NOTCH, WIDTH 0.1 | any | 48 | the whine |
| Turn the phase, not the level | AP | BW | 12 | where two speakers meet |

## Controls

| Control | |
|---|---|
| screen | the corner (HP / LP / AP) or the centre (BP / NOTCH), red dot matrix |
| TYPE | HP · LP · BP · NOTCH · AP (all-pass: flat, the phase turned, to line one speaker up with another) |
| ALIGN | BW Butterworth · BES Bessel · LR Linkwitz-Riley (−6 dB at the corner, a Butterworth squared, for crossovers) |
| FREQ | 10 Hz … 22 kHz |
| SLOPE | 6 … 48 dB/oct (orders 1 … 8; a Linkwitz-Riley runs the next even order). BP: the skirts, 6 dB/oct a section; NOTCH: 12 dB/oct a section, deeper and wider |
| WIDTH | BP / NOTCH: octaves between the −3 dB points, 0.05 … 4 |
| IN | in / out (out: straight through) |

Out flow `<source>.Filtered`.

## Reuse it

- The crate adds no block latency. The module `M464V` takes JSON settings; `VariableFilter` takes the Rust `Settings`.
- For a filter section of your own, use `wbs-filter-design`, not this crate.

## DSP

[`rust/`](rust), crate `wbs-variable-filter`. Its sections are [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` (`wbs-filter-design`), shared by the equalisers and the crossover, since no module repo imports another: the analogue prototypes (Butterworth
poles in closed form, Bessel poles as the roots of the reverse Bessel polynomial normalised to −3 dB, Linkwitz-Riley as a
Butterworth squared), one section per pole pair, f64 coefficients and state (a 48 dB/oct cut at 10 Hz is stable). HP and
LP sections are **magnitude-matched** (`matched.rs`: the prototype's poles by z = e^sT, the numerator fitted to the
prototype at DC, the section's frequency and Nyquist), so a cut at 12.5 kHz reads like its prototype at 16 kHz too; the
plain bilinear sections (`proto::design`) stay for the crossover, where a low and a high pass must sum to an all-pass.
`rbj.rs` there holds the bell, shelf, notch and band-pass sections (the M462 family's `eq.rs`). The insert's JSON settings are `insert.rs`; Ward-Beck-Plugin-Core `inserts`
(`repo_modules.rs`) takes the crate by git URL and lists it as the insert `M464V`.

## Face

[`web/M464V.ts`](web/M464V.ts): drawn and driven by the XTM's `src/modules/insert-rack.ts`; the FILTERS bucket
(the XTM's `src/views/filters-view.ts`) puts four in bucket 4.

## Test

[TEST.md](TEST.md) holds the test procedure and the link check.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
