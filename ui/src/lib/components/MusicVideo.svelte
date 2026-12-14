<!--
	The picture of the song that is playing (SPEC M18).

	The sound never comes from here: the element is muted, and the Onsa
	engine plays the song through its own path, bit-perfect and exclusive
	included. The picture follows the engine's clock. Between two position
	reports the clock is carried forward from the last one; a small drift is
	caught up by playing a little faster or slower, a large one (a seek, a
	stall) by jumping straight to where the sound is.
-->
<script lang="ts">
	import { videoUrl } from '$lib/backend';
	import { player } from '$lib/player.svelte';

	let { trackId, onbroken }: { trackId: number; onbroken: () => void } = $props();

	/** Past this much the picture jumps rather than catches up, in seconds. */
	const JUMP = 0.15;
	/** Within this much the picture is left alone. */
	const CLOSE = 0.03;
	/** How often the drift is looked at, in milliseconds. */
	const EVERY = 200;

	let video = $state<HTMLVideoElement | null>(null);
	const playing = $derived(player.snapshot?.state === 'playing');

	/** The last position the engine reported, and when it arrived. */
	let anchor = { seconds: 0, at: 0 };
	$effect(() => {
		anchor = { seconds: player.position, at: performance.now() };
	});

	/** Where the sound is now, by the engine's clock. */
	function sound(): number {
		const since = playing ? (performance.now() - anchor.at) / 1000 : 0;
		return anchor.seconds + since;
	}

	$effect(() => {
		const element = video;
		if (!element) return;
		if (playing) element.play().catch(() => {});
		else {
			element.pause();
			element.currentTime = sound();
		}
	});

	$effect(() => {
		const element = video;
		if (!element) return;
		const timer = setInterval(() => {
			if (element.readyState < 1) return;
			// A video that reached its end stays paused; a repeating song goes on.
			if (playing && element.paused) element.play().catch(() => {});
			const drift = element.currentTime - sound();
			if (Math.abs(drift) > JUMP || (!playing && Math.abs(drift) > CLOSE)) {
				element.currentTime = Math.max(0, sound());
				element.playbackRate = 1;
			} else if (Math.abs(drift) > CLOSE) {
				// Ahead slows down, behind speeds up; never by more than 10%.
				element.playbackRate = Math.min(1.1, Math.max(0.9, 1 - drift));
			} else {
				element.playbackRate = 1;
			}
		}, EVERY);
		return () => clearInterval(timer);
	});
</script>

<!-- Muted on purpose: the sound is the engine's. -->
<video
	bind:this={video}
	src={videoUrl(trackId)}
	muted
	playsinline
	preload="auto"
	disablepictureinpicture
	aria-hidden="true"
	onloadedmetadata={(event) => (event.currentTarget.currentTime = sound())}
	onerror={onbroken}
></video>

<style>
	video {
		width: 100%;
		height: 100%;
		object-fit: contain;
		display: block;
		background: var(--onsa-surface-well);
	}
</style>
