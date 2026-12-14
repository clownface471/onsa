/**
 * Download suggestions from YouTube's Mix (M20).
 *
 * Shared by the Downloads page, where they are shown, and the song menu,
 * where "find a Mix from this song" starts a search.
 */

import { navigate } from '$lib/app.svelte';
import {
	mixIgnore,
	mixSearch,
	mixSetOn,
	mixState,
	urlTroubleOf,
	type MixState,
	type UrlTrouble
} from '$lib/backend';

let state = $state<MixState | null>(null);
let tab = $state<'fetch' | 'mix'>('fetch');
let trouble = $state<UrlTrouble | null>(null);
let searching = $state(false);
let read = false;

async function refresh(): Promise<void> {
	try {
		state = await mixState();
	} catch {
		// What was read last stays.
	}
}

export const mix = {
	get state(): MixState | null {
		if (!read) {
			read = true;
			void refresh();
		}
		return state;
	},
	get tab(): 'fetch' | 'mix' {
		return tab;
	},
	set tab(next: 'fetch' | 'mix') {
		tab = next;
	},
	get trouble(): UrlTrouble | null {
		return trouble;
	},
	get searching(): boolean {
		return searching || Boolean(state?.searching);
	},
	refresh,
	async setOn(on: boolean): Promise<void> {
		state = await mixSetOn(on);
		trouble = null;
		if (!on) tab = 'fetch';
	},
	/** Asks for the Mix of these songs, or of the favourites. */
	async search(trackIds: number[] | null): Promise<void> {
		searching = true;
		trouble = null;
		try {
			state = await mixSearch(trackIds);
		} catch (error) {
			trouble = urlTroubleOf(error) ?? { code: 'other', said: null };
			await refresh();
		} finally {
			searching = false;
		}
	},
	async ignore(ids: string[]): Promise<void> {
		state = await mixIgnore(ids);
	}
};

/** "Find a Mix from this song": shows the suggestions, then searches. */
export function mixFrom(trackId: number): void {
	tab = 'mix';
	navigate({ kind: 'downloads' });
	void mix.search([trackId]);
}
