/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M464V Variable Filter (DSP (Digital Signal Processing) audit 2026-12-13, issue #124; was FLT-1), the
 * M464 High Pass Low Pass Filter made continuous: any corner, any slope, five responses. The DSP is this repository's
 * rust/ (wbs-variable-filter), wrapped as the insert "M464V" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap
 * (/api/racks).
 *
 *   `1.25 kHz`  the red screen: the corner (HP / LP / AP) or the centre (BP / NOTCH), exact; the knob is coarse
 *   `TYPE`      `HP · LP · BP · NOTCH · AP` (all-pass: flat, the phase turned, to line one speaker up with another)
 *   `ALIGN`     `BW` (Butterworth) · `BES` (Bessel) · `LR` (Linkwitz-Riley: −6 decibels at the corner, for crossovers)
 *   `FREQ`      10 hertz … 22 kilohertz
 *   `SLOPE`     6 … 48 decibels an octave (BP: the skirts; NOTCH: 12 decibels an octave a section, deeper and wider)
 *   `WIDTH`     BP / NOTCH: octaves between the −3 decibel points, 0.05 … 4
 *   `IN`        the red key: in / out (out: straight through)
 *
 * Why a separate file: each module face has its own file. Used by: index.ts, and Filters.WBSps.ca (FILTERS rack 4).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel, its centre line and its two columns, in millimetres. Why: one module wide, as the M464. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2, LEFT_COLUMN = 14, RIGHT_COLUMN = 41.5;

/** The M464V panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'hz', at: [CENTRE, 184], width: 52 },
    { kind: 'knob', key: 'type', label: 'TYPE', values: ['hp', 'lp', 'bp', 'notch', 'ap'], at: [LEFT_COLUMN, 156], diameter: 11, minimum: 0, maximum: 4, step: 1, ticks: 5,
      fmt: (value) => ['HP', 'LP', 'BP', 'NOTCH', 'AP'][Math.round(value)] ?? '', scale: [[0, 'HP'], [1, 'LP'], [2, 'BP'], [3, 'N'], [4, 'AP']], small: true },
    { kind: 'text', at: [LEFT_COLUMN, 143], text: 'TYPE' },
    { kind: 'knob', key: 'family', label: 'ALIGN', values: ['bw', 'bes', 'lr'], at: [RIGHT_COLUMN, 156], diameter: 11, minimum: 0, maximum: 2, step: 1, ticks: 3,
      fmt: (value) => ['BUTTERWORTH', 'BESSEL', 'LINKWITZ-RILEY'][Math.round(value)] ?? '', scale: [[0, 'BW'], [1, 'BES'], [2, 'LR']], small: true },
    { kind: 'text', at: [RIGHT_COLUMN, 143], text: 'ALIGN' },
    { kind: 'knob', key: 'hz', label: 'FREQ', at: [CENTRE, 117], diameter: 18, barrel: true, minimum: 10, maximum: 22000, log: true, unit: 'Hz', ticks: 8,
      scale: [[10, '10'], [100, '100'], [1000, '1k'], [10000, '10k'], [22000, '22k']] },
    { kind: 'text', at: [CENTRE, 96], text: 'FREQ Hz' },
    { kind: 'knob', key: 'slope', label: 'SLOPE', at: [LEFT_COLUMN, 76], diameter: 11, minimum: 6, maximum: 48, step: 6, unit: 'dB/oct', ticks: 8, flute: true,
      scale: [[6, '6'], [24, '24'], [48, '48']] },
    { kind: 'text', at: [LEFT_COLUMN, 63], text: 'dB/oct' },
    { kind: 'knob', key: 'width', label: 'WIDTH', at: [RIGHT_COLUMN, 76], diameter: 11, minimum: 0.05, maximum: 4, log: true, step: 0.01, unit: 'oct', ticks: 5, flute: true,
      scale: [[0.05, '.05'], [0.5, '.5'], [4, '4']] },
    { kind: 'text', at: [RIGHT_COLUMN, 63], text: 'WIDTH oct' },
    { kind: 'led', label: 'IN', at: [CENTRE, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [CENTRE, 46], to: [CENTRE, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: filtering)', at: [CENTRE, 34], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('FLT', [CENTRE, 34]),
  ],
};

/** Gives a frequency as the screen shows it: three figures and the unit, hertz or kilohertz. Why: as exact as the corner is set. */
export const frequencyText = (hertz: number) => (hertz >= 1000 ? `${(hertz / 1000).toPrecision(3)} kHz` : `${hertz.toPrecision(3)} Hz`);

/** Makes an M464V face with id `id`. Why: the FILTERS rack puts four in rack 4. */
export function m464v(id: string): InsertFace {
  return {
    id, signalType: 'equaliser', label: 'VARIABLE FILTER', groups: [], panel: PANEL,
    html: (settings: Record<string, Setting>) => ({ hz: dotName(frequencyText(+(settings.hz ?? 80)), 8) }),
  };
}
