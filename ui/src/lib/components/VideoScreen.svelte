<!--
	The music video, with a way onto the whole screen (v1.13.0).

	The button, a double click on the picture, or F puts it there; Esc, F or
	the button again brings it back. On the whole screen the controls show
	while the mouse moves and go after a few seconds. The sound is still the
	engine's: this only moves the picture, so bit-perfect and exclusive
	output are untouched and the picture keeps following the engine's clock.
-->
<script lang="ts">
	import { onPhone, seek, togglePlay, windowSetFullscreen } from '$lib/backend';
	import { clock } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { lineAt, lyrics } from '$lib/lyrics.svelte';
	import { player } from '$lib/player.svelte';
	import { settings, updateDsp } from '$lib/settings.svelte';
	import Icon from './Icon.svelte';
	import MusicVideo from './MusicVideo.svelte';

	let { trackId, onbroken }: { trackId: number; onbroken: () => void } = $props();

	/** How long the controls stay after the mouse stops, in milliseconds. */
	const LINGER = 3000;
	/** The volume slider's bottom, which is silence (as in the transport). */
	const VOLUME_FLOOR = -60;

	let stage = $state<HTMLDivElement | null>(null);
	let full = $state(false);
	/** The webview would not take the element onto the screen (a phone's). */
	let byStyle = $state(false);
	let awake = $state(true);
	let words = $state(true);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const playing = $derived(player.snapshot?.state === 'playing');
	const duration = $derived(player.snapshot?.duration ?? 0);
	const volume = $derived(settings.value?.dsp.volumeDb ?? 0);
	const line = $derived.by(() => {
		const current = lyrics.words;
		if (!current?.synced || current.trackId !== trackId) return null;
		return current.lines[lineAt(current, player.position)]?.text ?? null;
	});

	function wake(): void {
		awake = true;
		clearTimeout(timer);
		timer = setTimeout(() => (awake = false), LINGER);
	}

	async function enter(): Promise<void> {
		full = true;
		wake();
		windowSetFullscreen(true).catch(() => {});
		try {
			// A phone's webview may not take an element onto the screen.
			if (onPhone || !stage) throw new Error('no element full screen');
			await stage.requestFullscreen();
			byStyle = false;
		} catch {
			// The page covers the window by itself instead, in the top layer
			// so nothing else on the page can sit over the picture.
			byStyle = true;
			stage?.setAttribute('popover', 'manual');
			stage?.showPopover?.();
		}
	}

	async function leave(): Promise<void> {
		full = false;
		if (byStyle && stage?.hasAttribute('popover')) {
			stage.hidePopover?.();
			stage.removeAttribute('popover');
		}
		byStyle = false;
		clearTimeout(timer);
		if (document.fullscreenElement) await document.exitFullscreen().catch(() => {});
		windowSetFullscreen(false).catch(() => {});
	}

	function toggle(): void {
		void (full ? leave() : enter());
	}

	$effect(() => {
		// Esc in the webview ends the element's full screen on its own; the
		// window follows.
		const ended = () => {
			if (!document.fullscreenElement && full && !byStyle) void leave();
		};
		document.addEventListener('fullscreenchange', ended);
		return () => {
			document.removeEventListener('fullscreenchange', ended);
			clearTimeout(timer);
			if (full) void leave();
		};
	});

	/** Whether a key went to a field rather than to the page. */
	function typing(target: EventTarget | null): boolean {
		return (
			target instanceof HTMLElement &&
			(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
		);
	}

	function onKey(event: KeyboardEvent): void {
		if (event.ctrlKey || event.metaKey || event.altKey || typing(event.target)) return;
		if (event.key === 'f' || event.key === 'F') {
			event.preventDefault();
			toggle();
		} else if (event.key === 'Escape' && full) {
			event.preventDefault();
			void leave();
		} else if (full) {
			wake();
		}
	}
</script>

<svelte:window onkeydown={onKey} />

<div
	class="stage"
	class:full
	class:by-style={byStyle}
	class:asleep={full && !awake}
	bind:this={stage}
	role="presentation"
	onpointermove={() => full && wake()}
	ondblclick={toggle}
>
	<MusicVideo {trackId} {onbroken} />

	{#if full}
		{#if words && line}
			<p class="line">{line}</p>
		{/if}
		<div class="controls" role="toolbar" aria-label={t('video.controls')}>
			<button
				type="button"
				class="icon-btn"
				aria-label={playing ? t('transport.pause') : t('transport.play')}
				onclick={() => togglePlay().catch(() => {})}
			>
				<Icon name={playing ? 'pause' : 'play'} />
			</button>
			<span class="numeric time">{clock(player.position)}</span>
			<input
				class="seek"
				type="range"
				min="0"
				max={Math.max(duration, 1)}
				step="0.1"
				value={player.position}
				aria-label={t('video.seek')}
				onchange={(event) => seek(Number(event.currentTarget.value)).catch(() => {})}
			/>
			<span class="numeric time">{clock(duration)}</span>
			<Icon name="volume" />
			<input
				class="volume"
				type="range"
				min={VOLUME_FLOOR}
				max="0"
				step="0.5"
				value={Math.max(volume, VOLUME_FLOOR)}
				aria-label={t('video.volume')}
				oninput={(event) => {
					const value = Number(event.currentTarget.value);
					updateDsp({ volumeDb: value <= VOLUME_FLOOR ? -90 : value });
				}}
			/>
			<button
				type="button"
				class="icon-btn"
				aria-label={t('video.lyrics')}
				aria-pressed={words}
				onclick={() => (words = !words)}
			>
				<Icon name="note" />
			</button>
			<button type="button" class="icon-btn" aria-label={t('video.exitFull')} onclick={() => void leave()}>
				<Icon name="mini" />
			</button>
		</div>
	{:else}
		<button type="button" class="icon-btn enter" aria-label={t('video.full')} onclick={toggle}>
			<Icon name="full" />
		</button>
	{/if}
</div>

<style>
	.stage {
		position: relative;
		width: 100%;
		height: 100%;
	}

	.enter {
		position: absolute;
		right: 6px;
		bottom: 6px;
		opacity: 0;
		background: rgb(0 0 0 / 0.55);
		transition: opacity 0.15s;
	}

	.stage:hover .enter,
	.enter:focus-visible {
		opacity: 1;
	}

	.full {
		background: rgb(0 0 0);
	}

	/* Where the webview has no full screen of its own (a phone). */
	.by-style {
		position: fixed;
		inset: 0;
		z-index: 1000;
		width: 100vw;
		height: 100vh;
		max-width: none;
		max-height: none;
		margin: 0;
		padding: 0;
		border: 0;
		color: inherit;
	}

	.asleep {
		cursor: none;
	}

	.asleep .controls,
	.asleep .line {
		opacity: 0;
		pointer-events: none;
	}

	.controls {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 14px 18px;
		background: linear-gradient(transparent, rgb(0 0 0 / 0.75));
		color: var(--onsa-text-primary);
		transition: opacity 0.3s;
	}

	.seek {
		flex: 1;
		accent-color: var(--onsa-role-position);
	}

	.volume {
		width: 110px;
		accent-color: var(--onsa-role-adjustable);
	}

	.time {
		font-size: 12px;
	}

	.line {
		position: absolute;
		left: 8%;
		right: 8%;
		bottom: 72px;
		margin: 0;
		text-align: center;
		font-family: var(--onsa-font-lyrics);
		font-size: clamp(18px, 3.2vw, 40px);
		color: var(--onsa-text-primary);
		text-shadow: 0 2px 8px rgb(0 0 0 / 0.9);
		transition: opacity 0.3s;
	}
</style>
