// Taste and mood suggestions (SPEC §15 M19): how reasons and moods are
// worded, and "Continue from this song".

import { navigate } from '$lib/app.svelte';
import { tasteContinue, type Mood, type Reason, type Suggestion, type Track } from '$lib/backend';
import { t } from '$lib/i18n/index.svelte';
import type { MessageKey } from '$lib/i18n/dictionary';
import { playContext } from '$lib/player.svelte';

const MOOD_KEYS: Record<Mood, MessageKey> = {
	'calm-dark': 'mood.calmDark',
	'calm-bright': 'mood.calmBright',
	'lively-dark': 'mood.livelyDark',
	'lively-bright': 'mood.livelyBright'
};

/** A mood's name: the listener's, or the neutral one from the map. */
export function moodTitle(mood: Mood, name: string | null): string {
	return name ?? t(MOOD_KEYS[mood]);
}

/** One short line on why a song is suggested. */
export function reasonText(reason: Reason): string {
	switch (reason.kind) {
		case 'usualHour':
			return t('reason.usualHour', { hour: String(reason.hour).padStart(2, '0') });
		case 'longUnheard':
			return reason.days === null
				? t('reason.longUnheardNever')
				: t('reason.longUnheard', { plays: reason.plays, days: reason.days });
		case 'newUnplayed':
			return reason.days === 0
				? t('reason.newToday')
				: t('reason.newUnplayed', { days: reason.days });
		case 'inMood':
			if (reason.plays >= 3) return t('reason.inMoodLiked');
			return reason.tempo === null
				? t('reason.inMood')
				: t('reason.inMoodTempo', { tempo: reason.tempo });
		case 'oftenAfter':
			return t('reason.oftenAfter', { times: reason.times });
		case 'sameArtist':
			return t('reason.sameArtist', { artist: reason.artist });
		case 'sameAlbum':
			return t('reason.sameAlbum', { album: reason.album });
		case 'sameGenre':
			return t('reason.sameGenre', { genre: reason.genre });
		case 'soundsAlike':
			return reason.tempo === null
				? t('reason.soundsAlike')
				: t('reason.soundsAlikeTempo', { tempo: reason.tempo });
		case 'liked':
			return reason.plays > 0 ? t('reason.liked') : t('reason.pick');
	}
}

let continuing = $state<{ seed: Track; items: Suggestion[] } | null>(null);

/** What "Continue from this song" lined up last. */
export const taste = {
	get continuing() {
		return continuing;
	}
};

/** Plays the song, then the songs suggested after it, and shows them. */
export async function continueFrom(seed: Track): Promise<void> {
	const items = await tasteContinue(seed.id);
	continuing = { seed, items };
	await playContext({ kind: 'tracks', ids: [seed.id, ...items.map((item) => item.track.id)], index: 0 });
	navigate({ kind: 'continueFrom' });
}
