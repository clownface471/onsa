/**
 * The lyrics run: many songs looked up one after another (SPEC M17).
 *
 * The backend does the work and keeps the list, so this only mirrors where
 * the run stands, from its events, and fetches the report when the run
 * has nothing left to do.
 */

import {
	EVENTS,
	lyricsBatchClear,
	lyricsBatchReport,
	lyricsBatchResume,
	lyricsBatchStart,
	lyricsBatchStatus,
	lyricsBatchStop,
	on,
	type LyricsBatchItem,
	type LyricsBatchScope,
	type LyricsBatchStatus
} from '$lib/backend';

let status = $state<LyricsBatchStatus | null>(null);
let report = $state<LyricsBatchItem[]>([]);

export const lyricsBatch = {
	get status() {
		return status;
	},
	/** The songs done so far; read again whenever the run pauses or ends. */
	get report() {
		return report;
	}
};

async function take(next: LyricsBatchStatus): Promise<void> {
	status = next;
	if (!next.running) report = await lyricsBatchReport().catch(() => []);
}

/** Reads where the run stands, and keeps up with it. Call from a page. */
export function followLyricsBatch(): void {
	$effect(() => {
		let stop: (() => void) | undefined;
		let gone = false;
		void lyricsBatchStatus()
			.then(take)
			.catch(() => {});
		on<LyricsBatchStatus>(EVENTS.lyricsBatch, (next) => void take(next)).then((off) => {
			if (gone) off();
			else stop = off;
		});
		return () => {
			gone = true;
			stop?.();
		};
	});
}

export async function startLyricsBatch(scope: LyricsBatchScope): Promise<void> {
	await take(await lyricsBatchStart(scope));
}

export async function resumeLyricsBatch(): Promise<void> {
	await take(await lyricsBatchResume());
}

export async function stopLyricsBatch(): Promise<void> {
	await lyricsBatchStop();
}

export async function clearLyricsBatch(): Promise<void> {
	await take(await lyricsBatchClear());
}
