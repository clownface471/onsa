/**
 * "Fetch the video" for songs already in the library (SPEC M18).
 *
 * The videos go through the download queue; what is kept here is only the
 * last answer, so the Downloads page can say how many were queued and which
 * songs were passed over, and why.
 */

import { navigate } from '$lib/app.svelte';
import {
	downloadQueue,
	videoDownload,
	type LyricsBatchScope,
	type VideoAsked,
	type VideoHeight
} from '$lib/backend';

let last = $state<VideoAsked | null>(null);
/** The video height asked for next, shared by both ways in (M20 4). */
let height = $state<VideoHeight>(1080);
let read = false;

export const videos = {
	get last(): VideoAsked | null {
		return last;
	},
	clear(): void {
		last = null;
	},
	get height(): VideoHeight {
		if (!read) {
			read = true;
			// The last choice is kept by the downloader; it is read once.
			downloadQueue()
				.then((queue) => (height = queue.videoHeight))
				.catch(() => {});
		}
		return height;
	},
	set height(next: VideoHeight) {
		height = next;
	}
};

/** Asks for the videos of these songs, then shows the Downloads page. */
export async function fetchVideos(scope: LyricsBatchScope): Promise<void> {
	last = await videoDownload(scope, videos.height);
	navigate({ kind: 'downloads' });
}
