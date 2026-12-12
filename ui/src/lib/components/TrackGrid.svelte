<!--
	Every song as a grid of 16:9 thumbnails (SPEC M18), the other way of
	looking at the song list. Paged like the list: rows are fetched as they
	come into view.

	A song with a video plays a short muted preview: on a desktop when the
	pointer rests on it for a moment, on a phone while it is held down.
	Nothing plays by itself while scrolling, only one plays at a time, and
	none plays in power saving or when motion is to be reduced.
-->
<script lang="ts">
	import { coverUrl, onPhone, trackCount, tracksPage, videoUrl, type Track } from '$lib/backend';
	import { fileName } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { measure } from '$lib/layout.svelte';
	import { library } from '$lib/library.svelte';
	import { player, playContext } from '$lib/player.svelte';
	import VirtualList from './VirtualList.svelte';

	/** Smallest a tile may be (two across on a phone), the room its words take, and the gaps. */
	const TILE = onPhone ? 140 : 220;
	const CAPTION = 52;
	const GAP = 16;
	/** How long the pointer rests, or a finger holds, before a preview. */
	const HOVER_MS = 600;
	const HOLD_MS = 500;
	/** A preview starts this far into the song and repeats this long. */
	const START = 0.3;
	const LOOP_SECONDS = 8;

	let total = $state(0);
	let width = $state(800);
	$effect(() => {
		void library.version;
		trackCount()
			.then((count) => (total = count))
			.catch(() => {});
	});

	const columns = $derived(Math.max(1, Math.floor((width - GAP) / (TILE + GAP))));
	const tile = $derived(Math.floor((width - GAP * (columns + 1)) / columns));
	const tall = $derived(Math.round((tile * 9) / 16));
	const rows = $derived(Math.ceil(total / columns));

	const load = $derived.by(() => {
		const sort = library.sort;
		const descending = library.descending;
		const across = columns;
		return async (offset: number, limit: number): Promise<{ at: number; tracks: Track[] }[]> => {
			const tracks = await tracksPage(sort, descending, offset * across, limit * across);
			const cut: { at: number; tracks: Track[] }[] = [];
			for (let at = 0; at < tracks.length; at += across)
				cut.push({ at: offset * across + at, tracks: tracks.slice(at, at + across) });
			return cut;
		};
	});

	function play(index: number): void {
		playContext({
			kind: 'library',
			sort: library.sort,
			descending: library.descending,
			index
		}).catch(() => {});
	}

	/** The song whose preview is playing, if any. */
	let previewing = $state<number | null>(null);
	let waiting: ReturnType<typeof setTimeout> | undefined;

	function quiet(): boolean {
		return (
			player.snapshot?.savingPower === true ||
			window.matchMedia('(prefers-reduced-motion: reduce)').matches
		);
	}

	function soon(track: Track, after: number): void {
		clearTimeout(waiting);
		if (!track.hasVideo || quiet()) return;
		waiting = setTimeout(() => (previewing = track.id), after);
	}

	function stop(): void {
		clearTimeout(waiting);
		previewing = null;
	}

	/** A finger held long enough for a preview, so its lifting plays nothing. */
	let held = false;
	$effect(() => {
		if (previewing !== null && touching) held = true;
	});
	let touching = $state(false);

	/** A preview starts 30% in and goes round the same few seconds. */
	function begin(event: Event): void {
		const video = event.currentTarget as HTMLVideoElement;
		video.currentTime = (video.duration || 0) * START;
	}

	function round(event: Event): void {
		const video = event.currentTarget as HTMLVideoElement;
		const from = (video.duration || 0) * START;
		if (video.currentTime > from + LOOP_SECONDS || video.ended) {
			video.currentTime = from;
			video.play().catch(() => {});
		}
	}
</script>

<div class="grid-box" use:measure={(seen) => (width = seen)} onscrollcapture={stop}>
	{#if total === 0}
		<p class="muted empty">{t('library.empty')}</p>
	{:else}
		<VirtualList
			count={rows}
			rowHeight={tall + CAPTION + GAP}
			{load}
			version={`${library.version}:${columns}:${library.sort}:${library.descending}`}
			label={t('nav.tracks')}
		>
			{#snippet row(chunk: { at: number; tracks: Track[] } | undefined)}
				<div class="row" style:--tile="{tile}px" style:--tall="{tall}px" style:--columns={columns}>
					{#each chunk?.tracks ?? [] as track, i (track.id)}
						{@const picture = track.thumbId ?? track.coverId}
						<button
							type="button"
							class="song"
							title={track.title ?? fileName(track.path)}
							onclick={() => {
								// Letting go of a held preview is not a press.
								if (held) held = false;
								else play((chunk?.at ?? 0) + i);
							}}
							onpointerenter={(event) => {
								if (event.pointerType === 'mouse') soon(track, HOVER_MS);
							}}
							onpointerleave={stop}
							onpointerdown={(event) => {
								held = false;
								touching = event.pointerType !== 'mouse';
								if (touching) soon(track, HOLD_MS);
							}}
							onpointerup={(event) => {
								if (event.pointerType !== 'mouse') stop();
								touching = false;
							}}
							onpointercancel={stop}
							oncontextmenu={(event) => {
								// A finger held down asks for the preview, not a menu.
								if (track.hasVideo) event.preventDefault();
							}}
						>
							<span class="art">
								{#if previewing === track.id}
									<!-- Muted: a preview is for the eyes only. -->
									<video
										src={videoUrl(track.id)}
										muted
										autoplay
										playsinline
										disablepictureinpicture
										aria-hidden="true"
										onloadedmetadata={begin}
										ontimeupdate={round}
										onerror={stop}
									></video>
								{:else if picture !== null}
									<img src={coverUrl(picture, 512)} alt="" loading="lazy" />
								{/if}
							</span>
							<span class="ellipsis title">{track.title ?? fileName(track.path)}</span>
							<span class="ellipsis muted by">{track.artist ?? t('track.unknownArtist')}</span>
						</button>
					{/each}
				</div>
			{/snippet}
		</VirtualList>
	{/if}
</div>

<style>
	.grid-box {
		height: 100%;
		min-width: 0;
	}

	.row {
		display: grid;
		grid-template-columns: repeat(var(--columns), var(--tile));
		gap: 16px;
		padding: 16px 16px 0;
	}

	.song {
		display: grid;
		grid-template-rows: var(--tall) auto auto;
		gap: 4px;
		min-width: 0;
		padding: 0;
		border: 0;
		background: none;
		color: var(--onsa-text-primary);
		font: inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-user-select: none;
		user-select: none;
	}

	.art {
		width: var(--tile);
		height: var(--tall);
		border-radius: var(--onsa-radius-md);
		background: var(--onsa-surface-well);
		overflow: hidden;
		box-shadow: 0 6px 16px rgb(0 0 0 / 0.3);
	}

	.song:hover .art,
	.song:focus-visible .art {
		outline: 2px solid var(--onsa-role-adjustable);
		outline-offset: 2px;
	}

	/* A square cover sits whole in the 16:9 tile; a thumbnail fills it. */
	.art img,
	.art video {
		width: 100%;
		height: 100%;
		object-fit: contain;
		display: block;
	}

	.title {
		font-size: 13px;
	}

	.by {
		font-size: 12px;
	}

	.empty {
		padding: 16px;
	}
</style>
