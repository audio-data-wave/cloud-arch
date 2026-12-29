import { RMS_FLOOR_DB } from '../config';
import { clamp } from './time';

/** Linear RMS (full scale = 1) to dBFS. */
export const toDb = (rms: number) => 20 * Math.log10(Math.max(rms, 1e-9));

export const fmtDb = (rms: number) => `${toDb(rms).toFixed(1)} dBFS`;

/** dBFS mapped to [0, 1] for bar heights; RMS_FLOOR_DB and below is 0. */
export const dbToUnit = (db: number) => clamp((db - RMS_FLOOR_DB) / -RMS_FLOOR_DB, 0, 1);

export const fmtHz = (hz: number) => (hz >= 1000 ? `${(hz / 1000).toFixed(1)} kHz` : `${hz.toFixed(0)} Hz`);
