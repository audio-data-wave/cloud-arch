import { LIVE_THRESHOLD_MS, SEG_MS } from '../config';
import type { SegmentSummary } from '../api/types';

export const segStartMs = (s: SegmentSummary) => s.start_ts * 1000;
export const segEndMs = (s: SegmentSummary) => s.start_ts * 1000 + s.duration_ms;

/** 6 s slot index. Segments are aligned to slots (ADR-006); a short one may start mid-slot. */
export const slotOf = (ms: number) => Math.floor(ms / SEG_MS);

export function segmentAt(segments: readonly SegmentSummary[], ms: number): SegmentSummary | undefined {
  return segments.find((s) => segStartMs(s) <= ms && ms < segEndMs(s));
}

export function lastSegmentEndMs(segments: readonly SegmentSummary[]): number | null {
  return segments.length ? Math.max(...segments.map(segEndMs)) : null;
}

export type StreamStatus =
  | { kind: 'live'; lastEndMs: number }
  | { kind: 'offline'; lastEndMs: number }
  | { kind: 'quiet' } // no audio in the recent window
  | { kind: 'unknown' }; // still loading or failed

export function streamStatus(recent: readonly SegmentSummary[] | undefined, nowMs: number): StreamStatus {
  if (!recent) return { kind: 'unknown' };
  const last = lastSegmentEndMs(recent);
  if (last == null) return { kind: 'quiet' };
  return nowMs - last <= LIVE_THRESHOLD_MS ? { kind: 'live', lastEndMs: last } : { kind: 'offline', lastEndMs: last };
}
