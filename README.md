# M464V-Variable-Filter.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M464V Variable Filter

```mermaid
flowchart LR
    M464V__input(["RECEIVER"])
    M464V__rack{{"RACK ON"}}
    M464V__pre[/"PRE GAIN AND DRIVE"\]
    M464V__design[["SECTION DESIGN"]]
    M464V__in{{"IN"}}
    M464V__sections["FILTER CASCADE"]
    M464V__post[/"DRIVE OUT AND TRIM"\]
    M464V__output(["FILTERED FLOW"])
    M464V__input --> M464V__rack
    M464V__rack --> M464V__pre
    M464V__pre --> M464V__in
    M464V__in --> M464V__sections
    M464V__sections --> M464V__post
    M464V__post --> M464V__output
    M464V__rack --> M464V__output
    M464V__in --> M464V__post
    M464V__design -.-> M464V__sections
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M464V Variable Filter** | ANY CORNER, ANY SLOPE, FIVE FILTER TYPES | [#filters-4](https://xtm.wbsps.ca/#filters-4) | new; from [M464](https://github.com/WardBeckSystems/MODULES.FILTERS.M464-High-Pass-Low-Pass-Filter) | [wbs-variable-filter](https://github.com/WardBeckSystems/M464V-Variable-Filter.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M464V Variable Filter** of the Ward-Beck XTM (FILTERS → FILTERS, bucket 4): the M464 High Pass Low Pass Filter
made continuous. Any corner, any slope, five responses, as an insert on any flow (1 … 64 channels) run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of 2026-12-13
(2026\|59), issue [XTM.WBSps.ca#124](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/124) (was FLT-1).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M464V Variable Filter

#### What it is for

The M464V is one filter with a free frequency, a free slope and five types. Use it when the fixed steps of an M464 do not fit, or when you need a band pass, a notch or an all pass.

#### How it works

The Audio Tap runs the M464V as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Filtered at the end; the source flow does not change. TYPE selects what the filter does at FREQ. ALIGN selects the shape of its edge, and dB/oct how steep it is.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Filtered, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Frequency screen** | Shows the frequency of the filter. |
| 3 | **TYPE** | Selects the filter: HP cuts the lows, LP cuts the highs, BP keeps a band, N removes a band, AP turns only the phase. It starts at HP. |
| 4 | **ALIGN** | Selects the shape of the edge: BW (Butterworth), BES (Bessel) or LR (Linkwitz-Riley). It starts at BW. |
| 5 | **FREQ** | Sets the frequency, from 10 Hz to 22 kHz. It starts at 80 Hz. |
| 6 | **dB/oct** | Sets how steep the edge is, from 6 to 48 dB for each octave in steps of 6. It starts at 24. LR uses the next step that it has, so 18 becomes 24. |
| 7 | **WIDTH oct** | Sets the width of BP and N, from 0.05 to 4 octaves. It starts at 1. The other types do not use it. |
| 8 | **IN lamp** | The red lamp lights while the module is in. |
| 9 | **FLT** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to remove rumble at an exact frequency

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push FLT until the IN lamp lights.
3. Set TYPE to HP.
4. Turn FREQ until the screen shows the frequency that you want.
5. Turn dB/oct up when rumble is left.
6. At an M470W, pick the .Filtered flow at HEADPHONE and push LISTEN.

**Result:** The tones below the frequency on the screen are gone.

#### How to remove one narrow tone

1. Set TYPE to N.
2. Turn WIDTH oct to 0.1.
3. Turn FREQ until the tone disappears.
4. Turn WIDTH oct up a little when the tone moves.

**Result:** The tone is gone, and the tones beside it stay.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| WIDTH oct does nothing. | TYPE is at HP, LP or AP. | Set TYPE to BP or N. |
| With AP you hear no change. | An all pass keeps all levels and turns only the phase. | Listen to the flow together with a second path of the same sound. |
| The controls move, but the sound does not change. | You listen to the source flow, or FLT is out. | Pick the .Filtered flow at the listener, and push FLT until its lamp lights. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M464V Variable Filter" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: FILTERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M464V for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#filters-4](https://xtm.wbsps.ca/#filters-4). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH FLT until its lamp lights.
5. TURN FREQ until the screen shows the corner.
6. TURN dB/oct up for a steeper cut.
7. LISTEN to the .Filtered flow at an M470W.
<!-- /made:use -->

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M464V | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M464V | out | `wbs-rack-m464v`, named `<source>.Filtered` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m464v/slope` is `GetRacksM464vSlope` and `SetRacksM464vSlope`; by OSC, the address `/racks/m464v/slope`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M464V.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M464V",
  "module": "M464V",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "type": "hp",
    "family": "bw",
    "slope": 24,
    "hz": 80,
    "width": 1,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "…": "2 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M464V","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M464V","settings":{"slope":24}}'
curl -s localhost:8467/api/racks -d '{"id":"M464V","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m464v/on` | M464V · IN | bool | true, false | – | – | get, set |
| `racks/m464v/insert` | M464V · INSERT | bool | true, false | – | – | get, set |
| `racks/m464v/slope` | M464V · SLOPE | number | 6 … 48 | – | – | get, set |
| `racks/m464v/hz` | M464V · HZ | number | 10 … 22000 | – | – | get, set |
| `racks/m464v/width` | M464V · WIDTH | number | 0.05 … 4 | – | – | get, set |
| `racks/m464v/pre_gain_db` | M464V · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m464v/pre_drive` | M464V · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m464v/out_drive` | M464V · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m464v/out_db` | M464V · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-variable-filter`](https://github.com/WardBeckSystems/M464V-Variable-Filter.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `enum Response` | The response of the filter. |
| `fn word(self) -> &'static str` (`Response`) | The short name the API (Application Programming Interface) and the face use. |
| `fn from_word(word: &str) -> Option<Response>` (`Response`) | Reads a short name. |
| `struct Settings` | The controls of the filter. |
| `const MOST_SECTIONS: usize = 8` | The most sections a design takes (a band pass at 48 decibels an octave). |
| `fn clamped(mut self) -> Settings` (`Settings`) | Gives the settings inside their ranges: slope a multiple of 6 in 6 … 48, corner 10 hertz … 22 kilohertz, width 0.05 … 4 octaves. |
| `fn design(&self, rate: f64) -> Vec<Coef>` (`Settings`) | Gives the digital sections at `rate`. |
| `fn analogue_decibels(&self, frequency_hertz: f64) -> f64` (`Settings`) | Gives the analogue prototype's magnitude at `frequency_hertz`, in decibels (no warping). |
| `struct VariableFilter` | The filter over planar audio. |
| `fn new(settings: Settings) -> VariableFilter` (`VariableFilter`) | Makes a filter; it designs itself at the first block's rate. |
| `fn settings(&self) -> Settings` (`VariableFilter`) | Gives the settings that run now. |
| `fn set(&mut self, settings: Settings)` (`VariableFilter`) | Takes new settings; the design follows at once if the rate is known. |
| `fn process(&mut self, rate: u32, channels: &mut [&mut [f32]])` (`VariableFilter`) | Runs planar audio in place. |
| `fn response_decibels(&self, frequency_hertz: f64) -> f64` (`VariableFilter`) | Gives the magnitude of the running design at `frequency_hertz`, in decibels (0 before the first block). |
| `struct M464V` | The M464V insert. |
| `fn new() -> M464V` (`M464V`) | Makes the insert IN, at its default (HP Butterworth 24 decibels an octave, 80 hertz). |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M464V`) | Runs planar audio in place (nothing while out). |
| `fn settings(&self) -> Value` (`M464V`) | Gives the settings as JSON. |
| `fn set(&mut self, controls: &Map<String, Value>) -> Result<(), String>` (`M464V`) | Changes any controls; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`M464V`) | Gives the meters: `lamp` (IN lit), `order` (the poles running, 0 while out). |

Insert id: `M464V`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `order`.

### Face

| Export | File | What it is |
|---|---|---|
| `const frequencyText` | [web/M464V.ts](web/M464V.ts) | Gives a frequency as the screen shows it: three figures and the unit, hertz or kilohertz. |
| `m464v(id)` | [web/M464V.ts](web/M464V.ts) | Makes an M464V face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `type`, `family`, `hz`, `slope`, `width`, `insert`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-variable-filter = { git = "https://github.com/WardBeckSystems/M464V-Variable-Filter.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-variable-filter` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M464V` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M464V` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Variable-Filter.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/filters-view.ts`):

  ```ts
  import { m464v } from '../../Variable-Filter.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- The crate adds no block latency. The module `M464V` takes JSON settings; `VariableFilter` takes the Rust `Settings`.
- For a filter section of your own, use `wbs-filter-design`, not this crate.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Variable-Filter.WBSps.ca
```
<!-- /made:test -->

[TEST.md](TEST.md) holds the test procedure and the link check.

## DSP

[`rust/`](rust/Cargo.toml), crate `wbs-variable-filter`. Its sections are [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` (`wbs-filter-design`), shared by the equalisers and the crossover, since no module repo imports another: the analogue prototypes (Butterworth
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

## MIDI 2.0

The files [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json) give the MIDI (Musical Instrument Digital Interface) 2.0 profile. The status is draft. The manufacturer identifier 7D is for development only. A tool writes these files. Do not edit them.

The Audio Tap makes no MIDI 2.0 device for an insert, and the M464V is an insert. The profile files list the parameters of
all inserts, not only of the M464V. To control the M464V, use `POST /api/racks`.

## Install and deploy

The face is part of the XTM. The DSP (Digital Signal Processing) crate `wbs-variable-filter` is part of the Audio Tap.

1. [Install the Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start). The release contains the insert.
2. Open the XTM.

To use a change of the source, do these steps:

1. The Audio Tap gets `wbs-variable-filter` through `wbs-inserts` of Ward-Beck-Plugin-Core. In a WBSps.ca checkout,
   `.cargo/config.toml` makes Cargo use the local clone. In other places, run `cargo update -p wbs-variable-filter` in the
   Audio Tap.
2. In the Audio Tap, run `linux/run.sh` to build and start it. Run `linux/install.sh` to install it as a service.
3. Put the commit of this repository in the `Variable-Filter.WBSps.ca` submodule of the XTM. Then build the XTM:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm ci
npm run dev      # a development page on this computer
npm run build    # the site, in dist/
```

To publish the site, the maintainer runs `./deploy.sh` in the XTM. It needs the server credentials.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
