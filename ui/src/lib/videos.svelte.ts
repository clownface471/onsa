/**
 * "Fetch the video" for songs already in the library (SPEC M18).
 *
 * The videos go through the download queue; what is kept here is only the
 * last answer, so the Downloads page can say how many were queued and which
 * songs were passed over, and why.
 */

import { navigate } from '$lib/app.svelte';
import { videoDownload, type LyricsBatchScope, type VideoAsked } from '$lib/backend';

let last = $state<VideoAsked | null>(null);

export const videos = {
	get last(): VideoAsked | null {
		return last;
	},
	clear(): void {
		last = null;
	}
};

/** Asks for the videos of these songs, then shows the Downloads page. */
export async function fetchVideos(scope: LyricsBatchScope): Promise<void> {
	last = await videoDownload(scope);
	navigate({ kind: 'downloads' });
}
