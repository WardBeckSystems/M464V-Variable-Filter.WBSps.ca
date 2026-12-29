# MIDI 2.0 profile: Variable-Filter.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m464v/family` | enum |
| `racks/m464v/hz` | number |
| `racks/m464v/insert` | bool |
| `racks/m464v/on` | bool |
| `racks/m464v/out_db` | number |
| `racks/m464v/out_drive` | number |
| `racks/m464v/pre_drive` | number |
| `racks/m464v/pre_gain_db` | number |
| `racks/m464v/slope` | number |
| `racks/m464v/type` | enum |
| `racks/m464v/width` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
