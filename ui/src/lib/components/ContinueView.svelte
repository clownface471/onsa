<!--
	"Continue from this song" (SPEC §15 M19): the song plays, then the songs
	suggested after it, in this order; each says why it was picked.
-->
<script lang="ts">
	import { coverUrl, failureKey } from '$lib/backend';
	import { fileName } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import { playContext } from '$lib/player.svelte';
	import { reasonText, taste } from '$lib/taste.svelte';
	import Icon from './Icon.svelte';

	let fault = $state<MessageKey | null>(null);
	const now = $derived(taste.continuing);

	function play(index: number): void {
		if (!now) return;
		const ids = [now.seed.id, ...now.items.map((item) => item.track.id)];
		playContext({ kind: 'tracks', ids, index }).catch((error) => (fault = failureKey(error)));
	}
</script>

<div class="continue">
	{#if now}
		<header>
			<h1 class="ellipsis">
				{t('continue.title', { title: now.seed.title ?? fileName(now.seed.path) })}
			</h1>
			<p class="muted note">{t('continue.what')}</p>
		</header>
		{#if fault}
			<p class="fault-text note">{t(fault)}</p>
		{/if}
		{#if now.items.length === 0}
			<p class="muted note">{t('continue.none')}</p>
		{:else}
			<ol>
				{#each now.items as item, index (item.track.id)}
					{@const picture = item.track.thumbId ?? item.track.coverId}
					<li>
						<button type="button" class="row" onclick={() => play(index + 1)}>
							<span class="art">
								{#if picture !== null}
									<img src={coverUrl(picture, 128)} alt="" loading="lazy" />
								{:else}
									<Icon name="note" />
								{/if}
							</span>
							<span class="words">
								<span class="ellipsis">{item.track.title ?? fileName(item.track.path)}</span>
								<span class="ellipsis muted by"
									>{item.track.artist ?? t('track.unknownArtist')}</span
								>
							</span>
							<span class="why">{reasonText(item.reason)}</span>
						</button>
					</li>
				{/each}
			</ol>
		{/if}
	{:else}
		<p class="muted note">{t('continue.nothing')}</p>
	{/if}
</div>

<style>
	.continue {
		height: 100%;
		min-height: 0;
		padding: 14px 16px 24px;
		overflow-y: auto;
		scrollbar-width: thin;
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
	}

	ol {
		display: grid;
		gap: 2px;
		margin: 14px 0 0;
		padding: 0;
		list-style: none;
	}

	.row {
		display: grid;
		grid-template-columns: 40px minmax(0, 1fr) minmax(0, 1fr);
		align-items: center;
		gap: 12px;
		width: 100%;
		padding: 6px 8px;
		border: 0;
		border-radius: var(--onsa-radius-sm);
		background: none;
		color: var(--onsa-text-primary);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.row:hover,
	.row:focus-visible {
		background: var(--onsa-surface-raised);
	}

	.art {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		border-radius: var(--onsa-radius-sm);
		background: var(--onsa-surface-well);
		color: var(--onsa-text-secondary);
		overflow: hidden;
	}

	.art img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.words {
		display: grid;
		min-width: 0;
	}

	.by {
		font-size: 12px;
	}

	.why {
		font-size: 12px;
		color: var(--onsa-role-position);
	}

	/* A phone has no room for a third column: the reason goes below. */
	:global(:root[data-onsa-touch]) .row {
		grid-template-columns: 40px minmax(0, 1fr);
		min-height: 48px;
	}

	:global(:root[data-onsa-touch]) .why {
		grid-column: 2;
	}
</style>
