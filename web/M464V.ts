/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M464V Variable Filter (DSP audit 2026-12-13, issue #124; was FLT-1), the M464 High Pass Low Pass
 * Filter made continuous: any corner, any slope, five responses. The DSP is this repo's rust/ (wbs-variable-filter),
 * wrapped as the insert "M464V" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap (/api/racks).
 *
 *   1.25 kHz  the red screen: the corner (HP / LP / AP) or the centre (BP / NOTCH), exact; the knob is coarse
 *   TYPE      HP · LP · BP · NOTCH · AP (all-pass: flat, the phase turned, to line one speaker up with another)
 *   ALIGN     BW (Butterworth) · BES (Bessel) · LR (Linkwitz-Riley: −6 dB at the corner, for crossovers)
 *   FREQ      10 Hz … 22 kHz
 *   SLOPE     6 … 48 dB/oct (BP: the skirts; NOTCH: 12 dB/oct a section, deeper and wider)
 *   WIDTH     BP / NOTCH: octaves between the −3 dB points, 0.05 … 4
 *   IN        the red key: in / out (out: straight through)
 *
 * Why a separate file: each module face has its own file. Used by: index.ts, and Filters.WBSps.ca (FILTERS rack 4).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel, its centre line and its two columns, mm. Why: one module wide, as the M464. */
const W = 55.49, C = W / 2, L = 14, R = 41.5;

/** The M464V panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'hz', at: [C, 184], w: 52 },
    { kind: 'knob', key: 'type', label: 'TYPE', values: ['hp', 'lp', 'bp', 'notch', 'ap'], at: [L, 156], d: 11, min: 0, max: 4, step: 1, ticks: 5,
      fmt: (v) => ['HP', 'LP', 'BP', 'NOTCH', 'AP'][Math.round(v)] ?? '', scale: [[0, 'HP'], [1, 'LP'], [2, 'BP'], [3, 'N'], [4, 'AP']], small: true },
    { kind: 'text', at: [L, 143], s: 'TYPE' },
    { kind: 'knob', key: 'family', label: 'ALIGN', values: ['bw', 'bes', 'lr'], at: [R, 156], d: 11, min: 0, max: 2, step: 1, ticks: 3,
      fmt: (v) => ['BUTTERWORTH', 'BESSEL', 'LINKWITZ-RILEY'][Math.round(v)] ?? '', scale: [[0, 'BW'], [1, 'BES'], [2, 'LR']], small: true },
    { kind: 'text', at: [R, 143], s: 'ALIGN' },
    { kind: 'knob', key: 'hz', label: 'FREQ', at: [C, 117], d: 18, barrel: true, min: 10, max: 22000, log: true, unit: 'Hz', ticks: 8,
      scale: [[10, '10'], [100, '100'], [1000, '1k'], [10000, '10k'], [22000, '22k']] },
    { kind: 'text', at: [C, 96], s: 'FREQ Hz' },
    { kind: 'knob', key: 'slope', label: 'SLOPE', at: [L, 76], d: 11, min: 6, max: 48, step: 6, unit: 'dB/oct', ticks: 8, flute: true,
      scale: [[6, '6'], [24, '24'], [48, '48']] },
    { kind: 'text', at: [L, 63], s: 'dB/oct' },
    { kind: 'knob', key: 'width', label: 'WIDTH', at: [R, 76], d: 11, min: 0.05, max: 4, log: true, step: 0.01, unit: 'oct', ticks: 5, flute: true,
      scale: [[0.05, '.05'], [0.5, '.5'], [4, '4']] },
    { kind: 'text', at: [R, 63], s: 'WIDTH oct' },
    { kind: 'led', label: 'IN', at: [C, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [C, 46], to: [C, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: filtering)', at: [C, 34], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('FLT', [C, 34]),
  ],
};

/** Gives a frequency as the screen shows it (80.0 Hz, 1.25 kHz, 22.0 kHz). Why: three figures, as the corner is set. */
export const hzText = (v: number) => (v >= 1000 ? `${(v / 1000).toPrecision(3)} kHz` : `${v.toPrecision(3)} Hz`);

/** Makes an M464V face with id `id`. Why: the FILTERS rack puts four in rack 4. */
export function m464v(id: string): InsertFace {
  return {
    id, label: 'VARIABLE FILTER', groups: [], panel: PANEL,
    html: (s: Record<string, Setting>) => ({ hz: dotName(hzText(+(s.hz ?? 80)), 8) }),
  };
}
