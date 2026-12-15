<!--
	Clearing missing songs out of the library (v1.13.1): every one, or the
	one that was right-clicked. The list shows each file's full path and
	says what goes with it. Songs whose drive or folder cannot be read are
	shown apart and never offered: out of sight is not gone. No file is
	ever touched; the files are already gone.
-->
<script lang="ts">
	import { failureKey, forgetMissing, missingTracks, type MissingTrack } from '$lib/backend';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import Modal from './Modal.svelte';

	interface Props {
		/** Only these songs; every missing song when left out. */
		only?: number[];
		onclose: () => void;
	}

	const { only, onclose }: Props = $props();

	let songs = $state<MissingTrack[] | null>(null);
	let busy = $state(false);
	let cleared = $state<number | null>(null);
	let failure = $state<MessageKey | null>(null);

	$effect(() => {
		let alive = true;
		missingTracks()
			.then((list) => {
				if (alive) songs = only ? list.filter((song) => only.includes(song.id)) : list;
			})
			.catch((error) => {
				if (alive) failure = failureKey(error);
			});
		return () => {
			alive = false;
		};
	});

	const clearable = $derived((songs ?? []).filter((song) => !song.held));
	const held = $derived((songs ?? []).filter((song) => song.held));

	async function go(): Promise<void> {
		busy = true;
		failure = null;
		try {
			cleared = await forgetMissing(clearable.map((song) => song.id));
		} catch (error) {
			failure = failureKey(error);
		} finally {
			busy = false;
		}
	}

	const label = (song: MissingTrack) =>
		[song.artist, song.title].filter((part) => part && part.trim()).join(' — ');
</script>

<Modal title={t(only ? 'missing.oneTitle' : 'missing.title')} wide {onclose}>
	{#if cleared !== null}
		<p class="line">{t('missing.done', { n: cleared })}</p>
	{:else if songs === null}
		<p class="line muted">{t('missing.checking')}</p>
	{:else}
		{#if clearable.length > 0}
			<p class="line">{t('missing.what', { n: clearable.length })}</p>
			<p class="line caution-text">{t('missing.whatGoes')}</p>
			<p class="line muted">{t('missing.noFiles')}</p>
			<ul class="paths">
				{#each clearable as song (song.id)}
					<li>
						<span class="path numeric">{song.path}</span>
						{#if label(song)}<span class="muted">{label(song)}</span>{/if}
					</li>
				{/each}
			</ul>
		{:else if held.length === 0}
			<p class="line muted">{t('missing.none')}</p>
		{/if}
		{#if held.length > 0}
			<p class="line caution-text">{t('missing.held', { n: held.length })}</p>
			<ul class="paths">
				{#each held as song (song.id)}
					<li><span class="path numeric muted">{song.path}</span></li>
				{/each}
			</ul>
		{/if}
	{/if}
	{#if failure}<p class="line fault-text">{t(failure)}</p>{/if}

	{#snippet footer()}
		{#if cleared !== null || clearable.length === 0}
			<button type="button" class="btn" onclick={onclose}>{t('editor.close')}</button>
		{:else}
			<button type="button" class="btn" onclick={onclose}>{t('playlist.cancel')}</button>
			<button type="button" class="btn caution" disabled={busy} onclick={go}>
				{t('missing.confirm', { n: clearable.length })}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.line {
		margin: 0 0 8px;
		font-size: 13px;
		color: var(--onsa-text-primary);
	}

	.caution-text {
		color: var(--onsa-role-caution);
	}

	.paths {
		list-style: none;
		margin: 0 0 12px;
		padding: 0;
		max-height: 40vh;
		overflow: auto;
		border: 1px solid var(--onsa-edge-dark);
		border-radius: 4px;
	}

	.paths li {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px 8px;
		font-size: 12px;
		border-bottom: 1px solid var(--onsa-edge-dark);
	}

	.paths li:last-child {
		border-bottom: none;
	}

	/* The full path, all of it: the listener is deciding by it. */
	.path {
		overflow-wrap: anywhere;
		color: var(--onsa-text-primary);
	}

	.btn.caution {
		border-color: var(--onsa-role-caution);
		color: var(--onsa-role-caution);
	}
</style>
