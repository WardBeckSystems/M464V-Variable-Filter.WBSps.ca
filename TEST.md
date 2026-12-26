# Test: M464V Variable Filter

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP, in [`rust/`](rust): `cargo test --release` (8 tests). The tests of the poles, the corners, `rbj` and `matched`
are in Ward-Beck-Plugin-Core: `cargo test -p wbs-filter-design`. The known answers:

| Test | Holds |
|---|---|
| `the_poles_give_the_closed_forms` | the poles of every family and order 1 … 8 give the prototype's closed form (Butterworth 1/(1+w^2n), LR its half-order square, Bessel its polynomial) to 1e-6 dB |
| `corners` | −3.01 dB at the corner (Butterworth, Bessel), −6.02 dB (LR); θ3 = s³+6s²+15s+15; the 2nd-order Bessel's −3 dB at 1.3617 rad/s |
| `the_bilinear_sections_are_the_prototype_exactly_at_the_warped_frequency` | HP / LP / BP / notch, every family, slope and corner (31.5 Hz … 12.5 kHz), 44.1 / 48 / 96 kHz: the bilinear design equals its prototype at fc·tan(πf/fs)/tan(πfc/fs) to 0.001 dB at the 31 third-octave points |
| `golden_31_points_within_half_a_decibel_of_the_analogue_prototype` | the issue's known answer: the running (matched) design within 0.5 dB of the unwarped prototype at the 31 third-octave points, 48 kHz, every family and slope: HP / LP corners 20 Hz … 4 kHz down to −20 dB, BP / notch centres to 2 kHz down to −12 dB, points to 12.5 kHz (over 20 000 points) |
| `the_all_pass_is_flat_and_turns_the_phase` | all-pass flat ± 0.01 dB at the 31 points; a Butterworth of order n turns n × 90° at the corner |
| `audio_through_the_filter_matches_the_design` | a sine through the running filter reads what the design says (± 0.05 dB), channels alike |
| `a_10_hertz_cut_at_48_decibels_per_octave_is_stable_and_clean` | DC gone, 1 kHz at 0 dB |
| `every_shape_is_its_prototype_pre_warped` (rbj) | bell, shelves, notch, band pass = their analogue prototypes, warped, to 1e-6 dB |
| `settings_snap_into_range` | settings outside a range or a step go to a permitted value |
| `settings_round_trip_and_are_checked`, `out_is_straight_through` | the insert keeps its settings and refuses a wrong one; OUT does not change the audio |
| matched | the fit basis, and each matched section meets its prototype at DC, its frequency and Nyquist |

Where the 0.5 dB does not hold (a second-order section cannot follow its prototype to Nyquist): a corner within an
octave of Nyquist (12.5 kHz and up at 48 kHz) and the deep skirts at 16 … 20 kHz; there the bilinear test above is the
known answer.

The insert, in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core):
`cargo test -p wbs-inserts` (M464V listed, cuts 250 Hz under a 1 kHz 48 dB/oct corner) and the golden file
`inserts/tests/golden/M464V.json` (Bessel LP 36 dB/oct at 2 kHz).

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Variable-Filter.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on FILTERS → FILTERS
(M464V shown), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, FILTERS → FILTERS, bucket 4.

1. On an M464V pick a flow on the RECEIVER (the screw below the module); its output `<source>.Filtered` appears.
2. HP, BW, 24 dB/oct, 80 Hz: rumble on a field mic goes, the voice stays.
3. LP, LR, 24 dB/oct, 100 Hz: only the sub's band is left.
4. NOTCH, 48 dB/oct, WIDTH 0.1, on a whine's frequency: the whine goes, the programme around it stays.
5. AP: no change in level; the phase turns (check against a second speaker on a phase meter).
6. IN off: straight through, the lamp goes out.

Last test by hand: not recorded yet.
