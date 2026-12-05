<!--
	"Find lyrics for all" (SPEC M17): the run over many songs, where it
	stands, a way to stop it and carry on, and what it found.

	A run only ever adds words. Songs that already have some — typed by the
	listener, in a .lrc, in the file's tags — are shown in the report as
	they are, marked as already there.
-->
<script lang="ts">
	import type { LyricsBatchItem } from '$lib/backend';
	import { failureKey } from '$lib/backend';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import { t } from '$lib/i18n/index.svelte';
	import {
		clearLyricsBatch,
		followLyricsBatch,
		lyricsBatch,
		resumeLyricsBatch,
		startLyricsBatch,
		stopLyricsBatch
	} from '$lib/lyricsBatch.svelte';

	interface Props {
		online: boolean;
	}

	let { online }: Props = $props();

	followLyricsBatch();

	let failure = $state<MessageKey | null>(null);

	const status = $derived(lyricsBatch.status);
	const left = $derived(status ? status.total - status.done : 0);
	// The wait is told once, as it starts; the seconds are counted down here.
	let waitFrom = $state(0);
	let now = $state(0);
	$effect(() => {
		if (status?.retryIn == null) return;
		waitFrom = performance.now();
		now = waitFrom;
		const tick = setInterval(() => (now = performance.now()), 1000);
		return () => clearInterval(tick);
	});
	const retryLeft = $derived(
		status?.retryIn == null
			? null
			: Math.max(0, Math.ceil(status.retryIn - (now - waitFrom) / 1000))
	);
	/** Songs passed over while the internet was off; carrying on asks again. */
	const passed = $derived(lyricsBatch.report.filter((item) => item.source === 'offline').length);
	const percent = $derived(
		status && status.total > 0 ? Math.round((status.done / status.total) * 100) : 0
	);
	const groups = $derived([
		{ kind: 'synced', key: 'lyricsBatch.synced' as MessageKey },
		{ kind: 'plain', key: 'lyricsBatch.plain' as MessageKey },
		{ kind: 'none', key: 'lyricsBatch.missing' as MessageKey }
	].map((group) => ({
		...group,
		items: lyricsBatch.report.filter((item) => item.kind === group.kind)
	})));

	async function act(action: () => Promise<void>): Promise<void> {
		try {
			await action();
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	function why(item: LyricsBatchItem): string {
		switch (item.source) {
			case 'edited':
			case 'file':
			case 'tag':
			case 'lrclib':
				return t(`lyrics.source.${item.source}`);
			case 'offline':
				return t('lyricsBatch.why.offline');
			case 'unknown':
				return t('lyricsBatch.why.unknown');
			case 'gone':
				return t('lyricsBatch.why.gone');
			case 'refused':
				return t('lyricsBatch.why.refused');
			default:
				return t('lyricsBatch.why.none');
		}
	}
</script>

<section aria-live="polite">
	<h2 class="label">{t('lyricsBatch.title')}</h2>
	<p class="note muted">{t('lyricsBatch.hint')}</p>
	{#if !online}
		<p class="note muted">{t('lyricsBatch.offlineNote')}</p>
	{/if}

	{#if status && status.total > 0}
		<p class="numeric">{t('lyricsBatch.progress', { done: status.done, total: status.total })}</p>
		<span class="bar" aria-hidden="true"><span class="fill" style:width="{percent}%"></span></span>
		{#if status.running && status.current}
			<p class="note muted ellipsis" title={status.current}>
				{t('lyricsBatch.current', { title: status.current })}
			</p>
		{/if}
		{#if status.running && retryLeft !== null}
			<p class="note caution-text numeric">{t('lyricsBatch.retrying', { n: retryLeft })}</p>
		{/if}
		{#if !status.running && left > 0}
			<p class="note">{t('lyricsBatch.paused', { n: left })}</p>
		{/if}
		{#if status.halted === 'unreachable'}
			<p class="note caution-text">{t('lyricsBatch.unreachable')}</p>
		{/if}
	{:else}
		<p class="note muted">{t('lyricsBatch.idle')}</p>
	{/if}

	<div class="actions">
		{#if status?.running}
			<button type="button" class="btn" onclick={() => act(stopLyricsBatch)}
				>{t('lyricsBatch.stop')}</button
			>
		{:else}
			{#if left > 0}
				<button type="button" class="btn" onclick={() => act(resumeLyricsBatch)}
					>{t('lyricsBatch.resume')}</button
				>
			{:else if online && passed > 0}
				<button type="button" class="btn" onclick={() => act(resumeLyricsBatch)}
					>{t('lyricsBatch.retryPassed', { n: passed })}</button
				>
			{/if}
			<button
				type="button"
				class="btn"
				onclick={() => act(() => startLyricsBatch({ kind: 'library' }))}
				>{t('lyricsBatch.wholeLibrary')}</button
			>
			{#if status && status.total > 0}
				<button type="button" class="btn" onclick={() => act(clearLyricsBatch)}
					>{t('lyricsBatch.clear')}</button
				>
			{/if}
		{/if}
	</div>

	{#if status && !status.running && status.done > 0}
		{#each groups as group (group.kind)}
			<details class="group">
				<summary>{t(group.key, { n: group.items.length })}</summary>
				<ul>
					{#each group.items as item (item.trackId)}
						<li>
							<span class="ellipsis" title={item.title}
								>{item.artist ? `${item.artist} — ${item.title}` : item.title}</span
							>
							<span class="muted">{why(item)}{item.had ? ` · ${t('lyricsBatch.had')}` : ''}</span>
						</li>
					{/each}
				</ul>
			</details>
		{/each}
	{/if}

	{#if failure}
		<p class="note fault-text">{t(failure)}</p>
	{/if}
</section>

<style>
	.bar {
		display: block;
		height: 5px;
		border-radius: 3px;
		background: var(--onsa-surface-well);
		overflow: hidden;
	}

	.fill {
		display: block;
		height: 100%;
		background: var(--onsa-role-active);
		transition: width var(--onsa-motion-fast) var(--onsa-ease);
	}

	p {
		margin: 0;
		font-size: 13px;
	}

	.caution-text {
		color: var(--onsa-role-caution);
	}

	.group summary {
		cursor: pointer;
		font-size: 13px;
	}

	.group ul {
		display: grid;
		gap: 4px;
		margin: 6px 0 0;
		padding: 0;
		list-style: none;
		max-height: 260px;
		overflow-y: auto;
	}

	.group li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 10px;
		font-size: 12.5px;
	}
</style>
