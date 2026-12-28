# Block diagrams: Variable-Filter.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M464V Variable Filter

Read from: [rust/src/filter.rs](rust/src/filter.rs), [rust/src/insert.rs](rust/src/insert.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m464v/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m464v/pre_gain_db` `racks/m464v/pre_drive` |
| SECTION DESIGN | control | HP, LP, all-pass (Butterworth, Bessel, Linkwitz-Riley) or band pass / notch; 10 Hz to 22 kHz, 6 to 48 dB/octave, width 0.05 to 4 octaves | `racks/m464v/hz` `racks/m464v/slope` `racks/m464v/width` |
| IN | switch | IN out: straight through | `racks/m464v/insert` |
| FILTER CASCADE | filter | Up to 8 sections; band pass stacks slope/6, notch slope/12; state reset when type, family or slope changes | – |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m464v/out_drive` `racks/m464v/out_db` |
| FILTERED FLOW | output | The output flow of the module | – |
