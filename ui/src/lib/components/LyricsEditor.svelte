<!--
	The listener's own words for the track playing (SPEC M17): pasted and
	tidied, then, if they like, timed by tapping along with the song.

	Words the song already has are never replaced without asking, and what
	replaces them stays in the edit history, so it can be taken back.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import {
		failureKey,
		lyricsFromTaps,
		lyricsSave,
		lyricsTidy,
		seek,
		togglePlay,
		type Lyrics
	} from '$lib/backend';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import { showWords } from '$lib/lyrics.svelte';
	import { player } from '$lib/player.svelte';
	import Confirm from './Confirm.svelte';
	import Modal from './Modal.svelte';

	interface Props {
		/** The words the track has now, if any. */
		words: Lyrics | null;
		/** What each source is called. */
		sourceName: (source: string) => string;
		onclose: () => void;
	}

	const { words, sourceName, onclose }: Props = $props();

	const trackId = $derived(player.snapshot?.track?.id ?? null);
	const title = $derived(player.snapshot?.track?.title ?? '');

	// What the song has now, as plain lines: the times are what tapping
	// sets again.
	let draft = $state(untrack(() => (words?.lines ?? []).map((line) => line.text).join('\n')));
	let mode = $state<'text' | 'tap'>('text');
	let busy = $state(false);
	let failure = $state<MessageKey | null>(null);
	/** The text waiting for the listener to agree to replacing what is there. */
	let asking = $state<string | null>(null);

	/** The lines that can be tapped: the ones with words on them. */
	let lines = $state<string[]>([]);
	/** When each line starts, in milliseconds, once tapped. */
	let times = $state<(number | null)[]>([]);
	const next = $derived(times.findIndex((time) => time === null));
	const tapped = $derived(times.filter((time) => time !== null).length);

	// The playhead is reported ten times a second; a tap between two reports
	// is placed by the clock since the last one, while the song plays.
	let heard = { seconds: 0, at: 0 };
	$effect(() => {
		heard = { seconds: player.position, at: performance.now() };
	});

	function now(): number {
		const playing = player.snapshot?.state === 'playing';
		const extra = playing ? (performance.now() - heard.at) / 1000 : 0;
		return Math.round((heard.seconds + extra) * 1000);
	}

	let tapButton: HTMLButtonElement | undefined = $state();
	let list: HTMLOListElement | undefined = $state();

	$effect(() => {
		// The line to tap next stays in view.
		const index = next;
		list?.querySelector(`[data-line="${index}"]`)?.scrollIntoView({ block: 'nearest' });
	});

	async function tidy(): Promise<void> {
		await act(async () => {
			draft = await lyricsTidy(draft);
		});
	}

	function toTap(): void {
		lines = draft
			.split('\n')
			.map((line) => line.trim())
			.filter((line) => line.length > 0);
		times = lines.map(() => null);
		mode = 'tap';
		queueMicrotask(() => tapButton?.focus());
	}

	function tap(): void {
		if (next < 0) return;
		// Never before the line above: lines are sung in the order written.
		const before = next > 0 ? (times[next - 1] ?? 0) : 0;
		times[next] = Math.max(now(), before + 10);
	}

	function undoTap(): void {
		const last = next < 0 ? times.length - 1 : next - 1;
		if (last >= 0) times[last] = null;
	}

	function startOver(): void {
		times = lines.map(() => null);
		seek(0).catch(() => {});
		tapButton?.focus();
	}

	function onTapKey(event: KeyboardEvent): void {
		if (event.key !== ' ' && event.key !== 'Enter') return;
		// The tap, not play and pause, and not a second click from the key.
		event.preventDefault();
		event.stopPropagation();
		if (!event.repeat) tap();
	}

	async function act(work: () => Promise<void>): Promise<void> {
		busy = true;
		failure = null;
		try {
			await work();
		} catch (error) {
			failure = failureKey(error);
		} finally {
			busy = false;
		}
	}

	async function text(): Promise<string> {
		return mode === 'tap' ? await lyricsFromTaps(lines, times) : draft;
	}

	async function save(replace: boolean, ready?: string): Promise<void> {
		if (trackId === null) return;
		const id = trackId;
		busy = true;
		failure = null;
		try {
			const words = ready ?? (await text());
			try {
				showWords(await lyricsSave(id, t('lyricsEdit.note'), words, replace));
				asking = null;
				onclose();
			} catch (error) {
				if (failureKey(error) === 'error.would_replace') asking = words;
				else throw error;
			}
		} catch (error) {
			failure = failureKey(error);
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={t('lyricsEdit.title', { title })} wide {onclose}>
	{#if mode === 'text'}
		<p class="note muted">{t('lyricsEdit.pasteHint')}</p>
		<textarea
			class="field words"
			rows="14"
			aria-label={t('lyricsEdit.words')}
			bind:value={draft}
			disabled={busy}
		></textarea>
		<div class="actions">
			<button type="button" class="btn" disabled={busy || !draft.trim()} onclick={tidy}
				>{t('lyricsEdit.tidy')}</button
			>
			<button type="button" class="btn" disabled={busy || !draft.trim()} onclick={toTap}
				>{t('lyricsEdit.toTap')}</button
			>
		</div>
	{:else}
		<p class="note muted">{t('lyricsEdit.tapHint')}</p>
		<div class="actions">
			<button
				bind:this={tapButton}
				type="button"
				class="btn tap"
				disabled={next < 0 || trackId === null}
				onclick={tap}
				onkeydown={onTapKey}>{t('lyricsEdit.tap')}</button
			>
			<button type="button" class="btn" onclick={() => togglePlay().catch(() => {})}
				>{t('lyricsEdit.playPause')}</button
			>
			<button type="button" class="btn" disabled={tapped === 0} onclick={undoTap}
				>{t('lyricsEdit.undoTap')}</button
			>
			<button type="button" class="btn" onclick={startOver}>{t('lyricsEdit.startOver')}</button>
			<span class="numeric muted count"
				>{t('lyricsEdit.tapped', { n: tapped, total: lines.length })}</span
			>
		</div>
		<ol class="lines" bind:this={list}>
			{#each lines as line, index (index)}
				<li data-line={index} class:next={index === next}>
					<span class="numeric time"
						>{times[index] === null
							? '—'
							: `${Math.floor((times[index] ?? 0) / 60000)}:${(((times[index] ?? 0) / 1000) % 60)
									.toFixed(2)
									.padStart(5, '0')}`}</span
					>
					<span class="text">{line}</span>
				</li>
			{/each}
		</ol>
		<div class="actions">
			<button type="button" class="btn" onclick={() => (mode = 'text')}
				>{t('lyricsEdit.toText')}</button
			>
		</div>
	{/if}
	{#if failure}
		<p class="note fault-text">{t(failure)}</p>
	{/if}

	{#snippet footer()}
		<button type="button" class="btn" onclick={onclose}>{t('playlist.cancel')}</button>
		<button
			type="button"
			class="btn"
			disabled={busy || trackId === null || (mode === 'text' ? !draft.trim() : tapped === 0)}
			onclick={() => save(false)}>{t('lyricsEdit.save')}</button
		>
	{/snippet}
</Modal>

{#if asking !== null}
	<Confirm
		title={t('lyricsEdit.replaceTitle')}
		message={t('lyricsEdit.replaceHint', { source: sourceName(words?.source ?? '') })}
		confirm={t('lyricsEdit.replace')}
		onconfirm={() => save(true, asking ?? undefined)}
		oncancel={() => (asking = null)}
	/>
{/if}

<style>
	p {
		margin: 0 0 10px;
		font-size: 13px;
	}

	.words {
		box-sizing: border-box;
		width: 100%;
		min-height: 220px;
		resize: vertical;
		font-family: inherit;
		font-size: 13px;
		line-height: 1.5;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		margin: 10px 0;
	}

	.btn.tap {
		min-width: 120px;
		border-color: var(--onsa-role-active);
		color: var(--onsa-role-active);
	}

	.count {
		margin-left: auto;
		font-size: 12px;
	}

	.lines {
		display: grid;
		gap: 2px;
		max-height: 260px;
		margin: 0;
		padding: 0;
		overflow-y: auto;
		list-style: none;
		scrollbar-width: thin;
	}

	.lines li {
		display: grid;
		grid-template-columns: 64px minmax(0, 1fr);
		gap: 10px;
		padding: 3px 6px;
		border-radius: var(--onsa-radius-sm);
		font-size: 13px;
		color: var(--onsa-text-secondary);
	}

	.lines li.next {
		background: var(--onsa-surface-well);
		color: var(--onsa-role-active);
	}

	.fault-text {
		color: var(--onsa-role-caution);
	}
</style>
