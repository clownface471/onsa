<!--
	For you (SPEC §15 M19): shelves of suggestions worked out on this device
	from plays, skips, ratings and what the songs sound like, each with a
	short reason. Shown from the first day, with a note that it gets better.
	Every suggestion can be refused, every mood named, and every refusal
	taken back from the "Hidden" list.
-->
<script lang="ts">
	import {
		coverUrl,
		failureKey,
		tasteForYou,
		tasteMark,
		type ForYou,
		type MarkKind,
		type Shelf,
		type Suggestion
	} from '$lib/backend';
	import { fileName } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import { library } from '$lib/library.svelte';
	import { player, playContext } from '$lib/player.svelte';
	import { continueFrom, moodTitle, reasonText } from '$lib/taste.svelte';
	import Icon from './Icon.svelte';
	import NamePrompt from './NamePrompt.svelte';

	let page = $state<ForYou | null>(null);
	let fault = $state<MessageKey | null>(null);
	/** The suggestion whose menu is open, and where. */
	let menu = $state<{ x: number; y: number; shelf: Shelf; item: Suggestion } | null>(null);
	let menuBox = $state<HTMLElement | null>(null);
	/** The mood shelf being named. */
	let naming = $state<Shelf | null>(null);

	const SHELF_TITLES: Record<Exclude<Shelf['kind'], 'mood'>, MessageKey> = {
		usualHour: 'forYou.usualHour',
		longUnheard: 'forYou.longUnheard',
		newUnplayed: 'forYou.newUnplayed'
	};

	function read(): void {
		tasteForYou()
			.then((found) => {
				page = found;
				fault = null;
			})
			.catch((error) => (fault = failureKey(error)));
	}

	// Again whenever the library changes or a song ends (plays count).
	$effect(() => {
		void library.version;
		void player.snapshot?.track?.id;
		read();
	});

	function title(shelf: Shelf): string {
		return shelf.kind === 'mood' && shelf.mood
			? moodTitle(shelf.mood, shelf.name)
			: t(SHELF_TITLES[shelf.kind as Exclude<Shelf['kind'], 'mood'>]);
	}

	function play(shelf: Shelf, index: number): void {
		const ids = shelf.items.map((item) => item.track.id);
		playContext({ kind: 'tracks', ids, index }).catch((error) => (fault = failureKey(error)));
	}

	function openMenu(event: MouseEvent, shelf: Shelf, item: Suggestion): void {
		event.preventDefault();
		event.stopPropagation();
		menu = { x: event.clientX, y: event.clientY, shelf, item };
	}

	// Kept inside the window, as the song list's menu is.
	$effect(() => {
		if (!menu || !menuBox) return;
		const box = menuBox.getBoundingClientRect();
		const dx = Math.max(4 - box.left, Math.min(0, window.innerWidth - 4 - box.right));
		const dy = Math.max(4 - box.top, Math.min(0, window.innerHeight - 4 - box.bottom));
		if (dx || dy) menu = { ...menu, x: menu.x + dx, y: menu.y + dy };
	});

	async function mark(kind: MarkKind, subject: string, value: string | null, active: boolean) {
		menu = null;
		try {
			await tasteMark(kind, subject, value, active);
			read();
		} catch (error) {
			fault = failureKey(error);
		}
	}

	function goOn(item: Suggestion): void {
		menu = null;
		continueFrom(item.track).catch((error) => (fault = failureKey(error)));
	}

	function hiddenLabel(kind: 'track' | 'artist' | 'notMood'): string {
		return t(kind === 'track' ? 'forYou.hiddenSong' : kind === 'artist' ? 'forYou.hiddenArtist' : 'forYou.hiddenMood');
	}
</script>

<div class="for-you">
	<header class="head">
		<h1>{t('nav.forYou')}</h1>
	</header>
	{#if page}
		<p class="muted note">
			{t('forYou.learning', { measured: page.measured, total: page.total })}
		</p>
	{/if}
	{#if fault}
		<p class="fault-text note">{t(fault)}</p>
	{/if}

	{#if page && page.shelves.length === 0}
		<p class="muted note">{t(page.total === 0 ? 'forYou.noSongs' : 'forYou.nothingYet')}</p>
	{/if}

	{#each page?.shelves ?? [] as shelf (shelf.kind + (shelf.mood ?? ''))}
		<section class="shelf">
			<div class="shelf-head">
				<h2 class="label">{title(shelf)}</h2>
				{#if shelf.kind === 'mood'}
					<button type="button" class="link" onclick={() => (naming = shelf)}>
						{t(shelf.name ? 'forYou.renameMood' : 'forYou.nameMood')}
					</button>
				{/if}
				<button type="button" class="chip" onclick={() => play(shelf, 0)}>
					<Icon name="play" />
					{t('forYou.playAll')}
				</button>
			</div>
			<ul class="cards">
				{#each shelf.items as item, index (item.track.id)}
					{@const picture = item.track.thumbId ?? item.track.coverId}
					<li class="card" oncontextmenu={(event) => openMenu(event, shelf, item)}>
						<button type="button" class="song" onclick={() => play(shelf, index)}>
							<span class="art">
								{#if picture !== null}
									<img src={coverUrl(picture, 512)} alt="" loading="lazy" />
								{:else}
									<Icon name="note" />
								{/if}
							</span>
							<span class="ellipsis name">{item.track.title ?? fileName(item.track.path)}</span>
							<span class="ellipsis muted by">{item.track.artist ?? t('track.unknownArtist')}</span>
							<span class="why">{reasonText(item.reason)}</span>
						</button>
						<button
							type="button"
							class="more"
							aria-label={t('forYou.choices')}
							onclick={(event) => openMenu(event, shelf, item)}
						>
							<Icon name="more" />
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/each}

	{#if page}
		<section class="hidden">
			<h2 class="label">{t('forYou.hidden')}</h2>
			{#if page.hidden.length === 0}
				<p class="muted note">{t('forYou.hiddenNone')}</p>
			{:else}
				<ul class="hidden-list">
					{#each page.hidden as one (one.kind + one.subject)}
						<li>
							<span class="label kind">{hiddenLabel(one.kind)}</span>
							<span class="ellipsis">
								{one.title ?? (one.path ? fileName(one.path) : one.subject)}{#if one.artist}<span class="muted"> · {one.artist}</span>{/if}
								{#if one.mood}<span class="muted">
										· {t('forYou.notThisMood', { mood: moodTitle(one.mood, one.moodName) })}</span
									>{/if}
							</span>
							<button type="button" class="link" onclick={() => mark(one.kind, one.subject, null, false)}>
								{t('forYou.undo')}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/if}
</div>

{#if menu}
	<!-- Closing the menu is what the backdrop is for; it is not a control. -->
	<div
		class="backdrop"
		role="presentation"
		onclick={() => (menu = null)}
		oncontextmenu={(event) => {
			event.preventDefault();
			menu = null;
		}}
	></div>
	<menu class="menu" bind:this={menuBox} style:left="{menu.x}px" style:top="{menu.y}px">
		<li>
			<button type="button" onclick={() => menu && goOn(menu.item)}>{t('forYou.continue')}</button>
		</li>
		<li>
			<button type="button" onclick={() => menu && mark('track', String(menu.item.track.id), null, true)}
				>{t('forYou.hideSong')}</button
			>
		</li>
		{#if menu.item.track.artist}
			<li>
				<button
					type="button"
					onclick={() => menu && mark('artist', menu.item.track.artist ?? '', null, true)}
					>{t('forYou.hideArtist', { artist: menu.item.track.artist })}</button
				>
			</li>
		{/if}
		{#if menu.shelf.kind === 'mood' && menu.shelf.mood}
			<li>
				<button
					type="button"
					onclick={() =>
						menu && mark('notMood', `${menu.item.track.id}:${menu.shelf.mood}`, null, true)}
					>{t('forYou.notMood')}</button
				>
			</li>
		{/if}
	</menu>
{/if}

{#if naming && naming.mood}
	<NamePrompt
		title={t('forYou.nameMoodTitle', { mood: moodTitle(naming.mood, null) })}
		value={naming.name ?? ''}
		confirm={t('forYou.saveName')}
		label={t('forYou.moodName')}
		onconfirm={(name) => {
			// Read before the dialog goes: closing it clears `naming`.
			const mood = naming?.mood;
			naming = null;
			if (mood) void mark('moodName', mood, name, true);
		}}
		oncancel={() => (naming = null)}
	/>
{/if}

<style>
	.for-you {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-height: 0;
		height: 100%;
		padding: 14px 16px 24px;
		overflow-y: auto;
		scrollbar-width: thin;
	}

	.head {
		display: flex;
		align-items: center;
	}

	h1 {
		margin: 0;
		font-size: 15px;
		font-weight: 500;
		color: var(--onsa-text-primary);
	}

	.note {
		margin: 6px 0 0;
		font-size: 12px;
		max-width: 70ch;
	}

	.shelf,
	.hidden {
		margin-top: 18px;
	}

	.shelf-head {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.shelf-head h2 {
		flex: 1 1 auto;
		min-width: 0;
		margin: 0;
		color: var(--onsa-role-label);
	}

	.chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
	}

	.chip :global(svg) {
		width: 13px;
		height: 13px;
	}

	.cards {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: 148px;
		gap: 12px;
		margin: 10px 0 0;
		padding: 0 0 8px;
		list-style: none;
		overflow-x: auto;
		scrollbar-width: thin;
		scroll-snap-type: x proximity;
	}

	.card {
		position: relative;
		min-width: 0;
		scroll-snap-align: start;
	}

	.song {
		display: grid;
		gap: 3px;
		width: 100%;
		padding: 0;
		border: 0;
		background: none;
		color: var(--onsa-text-primary);
		font: inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
	}

	.art {
		display: grid;
		place-items: center;
		width: 148px;
		height: 148px;
		border-radius: var(--onsa-radius-md);
		background: var(--onsa-surface-well);
		color: var(--onsa-text-secondary);
		overflow: hidden;
	}

	.art img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.art :global(svg) {
		width: 32px;
		height: 32px;
	}

	.song:hover .art,
	.song:focus-visible .art {
		outline: 2px solid var(--onsa-role-adjustable);
		outline-offset: 2px;
	}

	.name {
		margin-top: 4px;
		font-size: 13px;
	}

	.by {
		font-size: 12px;
	}

	.why {
		font-size: 11px;
		line-height: 1.3;
		color: var(--onsa-role-position);
	}

	.more {
		position: absolute;
		top: 4px;
		right: 4px;
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: color-mix(in srgb, var(--onsa-surface-raised) 85%, transparent);
		color: var(--onsa-text-primary);
		cursor: pointer;
	}

	:global(:root[data-onsa-touch]) .more {
		width: 48px;
		height: 48px;
		top: 0;
		right: 0;
		background: none;
	}

	.hidden h2 {
		margin: 0;
		color: var(--onsa-role-label);
	}

	.hidden-list {
		display: grid;
		gap: 2px;
		margin: 8px 0 0;
		padding: 0;
		list-style: none;
	}

	.hidden-list li {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 10px;
		padding: 6px 4px;
		font-size: 12px;
	}

	.kind {
		font-size: 10px;
	}

	.backdrop {
		position: fixed;
		inset: 0;
		z-index: 10;
	}

	.menu {
		position: fixed;
		z-index: 11;
		display: grid;
		max-width: 260px;
		margin: 0;
		padding: 4px;
		border: var(--onsa-hairline) solid var(--onsa-surface-line);
		border-radius: var(--onsa-radius-sm);
		background: var(--onsa-surface-raised);
		box-shadow: 0 10px 24px rgb(0 0 0 / 0.45);
		list-style: none;
	}

	.menu button {
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: var(--onsa-radius-sm);
		background: none;
		color: var(--onsa-text-primary);
		font: inherit;
		font-size: 12px;
		text-align: left;
		cursor: pointer;
	}

	:global(:root[data-onsa-touch]) .menu button {
		min-height: 48px;
		white-space: normal;
	}

	.menu button:hover,
	.menu button:focus-visible {
		background: var(--onsa-surface-well);
	}
</style>
