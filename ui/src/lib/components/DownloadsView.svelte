<!--
	The downloader (SPEC §7).

	The first thing this page does is say what Onsa would fetch, from where,
	and roughly how large it is — and then wait. Nothing is fetched until the
	button is pressed (SPEC §7.1). What comes back is checked against the
	checksum the release published before it is written anywhere.
-->
<script lang="ts">
	import {
		addFolder,
		binariesStatus,
		binariesUseSystem,
		binaryInstall,
		binaryStop,
		downloadChooseFolder,
		downloadKeepOutside,
		downloadProbe,
		downloadQueue,
		queueSummary,
		downloadResume,
		downloadSetAtOnce,
		downloadSetContents,
		downloadSetAlike,
		downloadJudge,
		type DownloadContents,
		type DownloadVerdict,
		downloadStart,
		downloadStop,
		EVENTS,
		failureKey,
		on,
		pickFolder,
		programOpenPage,
		urlTroubleOf,
		type Binaries,
		type BinaryStatus,
		type DownloadFormat,
		type VideoAsked,
		type DownloadQueue,
		type FetchProgress,
		type Probe,
		type QueueItem,
		type UrlTrouble,
		VIDEO_HEIGHTS,
		type VideoHeight
	} from '$lib/backend';
	import { clock, size } from '$lib/format';
	import { videos } from '$lib/videos.svelte';
	import { mix } from '$lib/mix.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import Icon from './Icon.svelte';

	let programs = $state<BinaryStatus[]>([]);
	let progress = $state<FetchProgress | null>(null);
	let failure = $state<MessageKey | null>(null);
	let useSystem = $state(true);
	let canConvert = $state(false);
	let busy = $state(false);

	/** The URL half of the page. */
	let url = $state('');
	let looking = $state(false);
	let probe = $state<Probe | null>(null);
	/**
	 * What went wrong with the URL, kept apart from the page's own failure.
	 *
	 * The programs list is read again on every download event, and each of
	 * those reads cleared the shared one — so the answer to a bad URL was
	 * wiped a moment after it appeared, and nothing was ever seen.
	 */
	let urlTrouble = $state<UrlTrouble | null>(null);
	/**
	 * Why fetching a program ended badly.
	 *
	 * Kept apart from `progress`, which is cleared the moment the fetch
	 * stops: the reason has to outlive the thing that failed, or the only
	 * account of it is a line in a log nobody opens.
	 */
	let installTrouble = $state<{ key: string; code: string; said: string | null } | null>(null);
	let picked = $state<Record<string, boolean>>({});
	/** What the library says of each thing offered, by URL (v1.14.0). */
	let verdicts = $state<Record<string, DownloadVerdict>>({});
	let format = $state<DownloadFormat>('original');
	/** The video too, beside the song (SPEC M18). Audio alone by default. */
	let withVideo = $state(false);
	let queue = $state<DownloadQueue | null>(null);

	$effect(() => {
		void look();
		void readQueue();
		const fetching = on<FetchProgress>(EVENTS.binary, (next) => {
			progress = next;
			// The reason outlives the fetch: `progress` is cleared as soon
			// as it stops, and the reason is what somebody needs afterwards.
			if (next.finished && next.failed) {
				installTrouble = { key: next.key, code: next.failed, said: next.said };
			}
		});
		// The queue says only that it changed; what it changed to is asked
		// for, so a burst of progress lines is one read rather than many.
		const going = on(EVENTS.downloads, () => void readQueue());
		return () => {
			void fetching.then((off) => off());
			void going.then((off) => off());
		};
	});

	async function readQueue(): Promise<void> {
		try {
			queue = await downloadQueue();
		} catch {
			// A queue that cannot be read leaves the last one standing.
		}
	}

	/** What is at the URL, without fetching any of it. */
	async function lookAtUrl(): Promise<void> {
		looking = true;
		probe = null;
		urlTrouble = null;
		try {
			const found = await downloadProbe(url.trim());
			// What the library has is asked before anything is ticked, so a
			// song already there is never started by a quick click.
			const said = await downloadJudge(found.entries).catch(() => [] as DownloadVerdict[]);
			verdicts = Object.fromEntries(
				found.entries.map((one, index) => [one.url, said[index] ?? { kind: 'new' }])
			);
			probe = found;
			// Already there, or perhaps: left unticked for the listener to choose.
			picked = Object.fromEntries(
				found.entries.map((one) => [
					one.url,
					verdicts[one.url].kind === 'new' || verdicts[one.url].kind === 'back'
				])
			);
		} catch (error) {
			urlTrouble = urlTroubleOf(error) ?? { code: 'other', said: null };
		} finally {
			looking = false;
		}
	}

	const chosen = $derived(
		(probe?.entries ?? []).filter((one) => picked[one.url] ?? true)
	);

	/** "N new, N had, N perhaps", counted before anything starts. */
	const tally = $derived.by(() => {
		const count = { fresh: 0, have: 0, maybe: 0 };
		for (const one of probe?.entries ?? []) {
			const kind = verdicts[one.url]?.kind ?? 'new';
			if (kind === 'have') count.have += 1;
			else if (kind === 'maybe') count.maybe += 1;
			else count.fresh += 1;
		}
		return count;
	});

	/** Ticks everything offered, whatever the library has. */
	function takeAll(): void {
		picked = Object.fromEntries((probe?.entries ?? []).map((one) => [one.url, true]));
	}

	/** Turns pointing out alike titles on or off; remembered. */
	async function setAlike(on: boolean): Promise<void> {
		try {
			queue = await downloadSetAlike(on);
			if (probe) {
				const said = await downloadJudge(probe.entries);
				verdicts = Object.fromEntries(
					probe.entries.map((one, index) => [one.url, said[index] ?? { kind: 'new' }])
				);
			}
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** Chooses where finished downloads go, or goes back to the default. */
	async function chooseFolder(back: boolean): Promise<void> {
		try {
			const path = back ? null : await pickFolder(t('downloads.chooseFolder'));
			if (!back && !path) return;
			queue = await downloadChooseFolder(path);
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** SPEC section 7.3's question, answered yes: the folder joins the library. */
	async function addOutputToLibrary(): Promise<void> {
		if (!queue?.folder) return;
		try {
			await addFolder(queue.folder);
			queue = await downloadQueue();
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** The same question, answered no: it stays outside, and is not asked again. */
	async function keepOutside(): Promise<void> {
		try {
			queue = await downloadKeepOutside();
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** Carries on with what was left waiting, from before Onsa was closed. */
	async function resume(): Promise<void> {
		try {
			queue = await downloadResume();
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	const leftWaiting = $derived(
		queue && !queue.running ? queue.items.filter((one) => one.state === 'waiting').length : 0
	);
	const askOutside = $derived(
		Boolean(queue?.folder) && !queue?.folderInLibrary && !queue?.outsideAccepted
	);

	const CONTENTS: { key: keyof DownloadContents; label: MessageKey }[] = [
		{ key: 'description', label: 'contents.description' },
		{ key: 'thumbnail', label: 'contents.thumbnail' },
		{ key: 'cover', label: 'contents.cover' },
		{ key: 'subtitles', label: 'contents.subtitles' }
	];

	/** Turns one part of what a download brings on or off; remembered. */
	async function setContents(key: keyof DownloadContents, on: boolean): Promise<void> {
		if (!queue) return;
		try {
			queue = await downloadSetContents({ ...queue.contents, [key]: on });
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** How many downloads run at once (SPEC section 7.3). */
	async function setAtOnce(next: number): Promise<void> {
		try {
			queue = await downloadSetAtOnce(next);
		} catch (error) {
			failure = failureKey(error);
		}
	}

	async function start(list: { url: string; title: string }[]): Promise<boolean> {
		try {
			queue = await downloadStart(
				list.map((one) => ({ url: one.url, title: one.title })),
				format,
				withVideo,
				videos.height
			);
			failure = null;
			return true;
		} catch (error) {
			failure = failureKey(error);
			return false;
		}
	}

	/** Downloads what was picked from the URL, and clears it. */
	async function startPicked(): Promise<void> {
		if (await start(chosen)) {
			probe = null;
			url = '';
		}
	}

	/** Mix suggestions ticked, by site id (M20 8). None are ticked at first. */
	let mixPicked = $state<Record<string, boolean>>({});
	const mixChosen = $derived(
		(mix.state?.groups ?? []).flatMap((group) => group.entries).filter((one) => mixPicked[one.id])
	);

	async function takeMix(): Promise<void> {
		if (await start(mixChosen)) {
			mixPicked = {};
			await mix.refresh();
		}
	}

	async function ignoreMix(): Promise<void> {
		try {
			await mix.ignore(mixChosen.map((one) => one.id));
			mixPicked = {};
		} catch (error) {
			failure = failureKey(error);
		}
	}

	async function toggleMix(on: boolean): Promise<void> {
		try {
			await mix.setOn(on);
			if (on) mix.tab = 'mix';
		} catch (error) {
			failure = failureKey(error);
		}
	}

	const MIX_WHY: Record<string, MessageKey> = {
		mixOff: 'mix.off',
		mixNoSeeds: 'mix.noSeeds',
		mixNoSource: 'mix.noSource',
		busy: 'mix.busy'
	};

	/** The time Mix may ask again, in the listener's own clock. */
	const pausedUntil = $derived(
		mix.state?.pausedUntil
			? new Date(mix.state.pausedUntil).toLocaleTimeString([], {
					hour: '2-digit',
					minute: '2-digit'
				})
			: null
	);

	const QUALITY: Record<VideoHeight, MessageKey> = {
		1080: 'downloads.q1080',
		1440: 'downloads.q1440',
		2160: 'downloads.q2160'
	};

	/** Video-only bytes a minute, measured on 2026-12-14 (two 4K MVs). */
	const PER_MINUTE: Record<VideoHeight, number> = {
		1080: 8.5e6,
		1440: 57e6,
		2160: 124e6
	};

	/** The video's size: exact for one video, estimated for a playlist (M20 3). */
	const videoSize = $derived.by(() => {
		if (!probe || !withVideo) return null;
		const exact = probe.videoSizes.find((one) => one.height === videos.height);
		if (!probe.playlist && exact) {
			return {
				text: t('downloads.videoSize', { size: size(exact.bytes) }),
				got: exact.got < videos.height ? exact.got : null
			};
		}
		const seconds = chosen.reduce((sum, one) => sum + (one.seconds ?? 0), 0);
		if (seconds <= 0) return null;
		return {
			text: t('downloads.videoSizeGuess', {
				size: size((seconds / 60) * PER_MINUTE[videos.height])
			}),
			got: null
		};
	});

	const SKIPPED: Record<VideoAsked['skipped'][number]['reason'], MessageKey> = {
		noSourceUrl: 'video.noSourceUrl',
		hasVideo: 'video.hasVideo',
		missing: 'video.missing'
	};

	const STATE: Record<QueueItem['state'], MessageKey> = {
		waiting: 'downloads.waiting',
		running: 'downloads.running',
		done: 'downloads.done',
		failed: 'downloads.failed',
		stopped: 'downloads.wasStopped'
	};

	/** The part of an audio-and-video download that is going. */
	const STAGE: Record<NonNullable<QueueItem['stage']>, MessageKey> = {
		audio: 'downloads.stageAudio',
		video: 'downloads.stageVideo',
		process: 'downloads.stageProcess'
	};

	/**
	 * Reading the list means running each program to ask its version, which
	 * takes a moment. Two reads can therefore be in the air at once — the
	 * one the page started with, and the one a switch just asked for — and
	 * the slower one must not land on top of the newer.
	 */
	let asked = 0;

	async function look(): Promise<void> {
		const mine = ++asked;
		try {
			const answer = await binariesStatus();
			if (mine === asked) take(answer);
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	/** What came back: the programs, and the setting as it is stored. */
	function take(answer: Binaries): void {
		programs = answer.programs;
		useSystem = answer.useSystem;
		canConvert = answer.canConvert;
		// A format that cannot be made is not a format to be left chosen.
		if (!canConvert) format = 'original';
	}

	async function install(key: string): Promise<void> {
		busy = true;
		installTrouble = null;
		progress = { key, done: 0, total: null, finished: false, failed: null, said: null };
		try {
			const after = await binaryInstall(key);
			asked += 1;
			programs = programs.map((one) => (one.key === after.key ? after : one));
			failure = null;
		} catch (error) {
			// The event that came with it says more than the code thrown
			// here; only when there was no event is this all there is.
			if (!installTrouble) failure = failureKey(error);
		} finally {
			busy = false;
			progress = null;
		}
	}

	async function toggleSystem(allowed: boolean): Promise<void> {
		useSystem = allowed;
		const mine = ++asked;
		try {
			const answer = await binariesUseSystem(allowed);
			if (mine === asked) take(answer);
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	const WHERE: Record<string, MessageKey> = {
		managed: 'programs.fromManaged',
		chosen: 'programs.fromChosen',
		system: 'programs.fromSystem',
		systemAnyway: 'programs.fromSystemAnyway'
	};

	const WHY: Record<string, MessageKey> = {
		notAUrl: 'downloads.notAUrl',
		noYtDlp: 'downloads.needYtDlp',
		refused: 'downloads.refused',
		failed: 'downloads.failed',
		noFfmpeg: 'downloads.noFfmpeg',
		noPlayableFormat: 'downloads.noPlayableFormat',
		unsupportedSite: 'downloads.unsupportedSite',
		needsSignIn: 'downloads.needsSignIn',
		geoBlocked: 'downloads.geoBlocked',
		gone: 'downloads.gone',
		tooManyAsks: 'downloads.tooManyAsks',
		notABot: 'downloads.notABot',
		siteRefused: 'downloads.siteRefused',
		cannotReach: 'downloads.cannotReach',
		siteBroken: 'downloads.siteBroken',
		other: 'downloads.otherTrouble',
		cannotRun: 'downloads.cannotRun',
		stopped: 'downloads.stopped',
		noVideo: 'downloads.noVideo',
		unreachable: 'downloads.unreachable',
		releaseGone: 'downloads.releaseGone',
		tooLarge: 'downloads.tooLarge',
		noChecksum: 'downloads.noChecksum',
		checksum: 'downloads.checksumFailed',
		cannotWrite: 'downloads.cannotWrite',
		unreadable: 'downloads.unreadable'
	};

	/** Which programs still have to arrive before anything can be downloaded. */
	const missing = $derived(programs.filter((one) => one.required && !one.present));
	const ready = $derived(missing.length === 0);
</script>

{#snippet choices(n: number, go: () => void, label: MessageKey = 'downloads.fetchCount')}
	<div class="row">
		<label class="inline">
			<span class="label">{t('downloads.format')}</span>
			<select class="field" bind:value={format}>
				<option value="original">{t('downloads.formatOriginal')}</option>
				<option value="mp3" disabled={!canConvert}>MP3</option>
				<option value="flac" disabled={!canConvert}>FLAC</option>
			</select>
		</label>
		<label class="inline">
			<span class="label">{t('downloads.what')}</span>
			<select
				class="field"
				value={withVideo ? 'video' : 'audio'}
				onchange={(event) => (withVideo = event.currentTarget.value === 'video')}
			>
				<option value="audio">{t('downloads.audioOnly')}</option>
				<option value="video">{t('downloads.audioAndVideo')}</option>
			</select>
		</label>
		{#if withVideo}
			<label class="inline">
				<span class="label">{t('downloads.quality')}</span>
				<select
					class="field"
					value={videos.height}
					onchange={(event) =>
						(videos.height = Number(event.currentTarget.value) as VideoHeight)}
				>
					{#each VIDEO_HEIGHTS as height (height)}
						<option value={height}>{t(QUALITY[height])}</option>
					{/each}
				</select>
			</label>
			{#if videoSize}
				<span class="numeric muted">
					{videoSize.text}{videoSize.got
						? ` · ${t('downloads.gotHeight', { h: videoSize.got })}`
						: ''}
				</span>
			{/if}
		{/if}
		<label class="inline">
			<span class="label">{t('downloads.atOnce')}</span>
			<select
				class="field numeric"
				value={queue?.atOnce ?? 2}
				onchange={(event) => setAtOnce(Number(event.currentTarget.value))}
			>
				{#each [1, 2, 3, 4] as count (count)}
					<option value={count}>{count}</option>
				{/each}
			</select>
		</label>
		<button type="button" class="btn primary" disabled={n === 0} onclick={go}>
			{t(label, { n })}
		</button>
	</div>
	{#if format !== 'original'}
		<p class="muted note">{t('downloads.conversionNote')}</p>
	{/if}
	{#if withVideo}
		<p class="muted note">{t('downloads.videoNote')}</p>
		{#if videos.height > 1080}
			<p class="muted note">{t('downloads.tallNote')}</p>
		{/if}
	{/if}
	{#if !canConvert}
		<p class="muted note">{t('downloads.withoutFfmpeg')}</p>
	{/if}
	{#if queue && canConvert}
		<details class="detail contents">
			<summary>{t('contents.title')}</summary>
			{#each CONTENTS as part (part.key)}
				<label class="row">
					<input
						type="checkbox"
						checked={queue.contents[part.key]}
						onchange={(event) => setContents(part.key, event.currentTarget.checked)}
					/>
					<span>{t(part.label)}</span>
					{#if part.key === 'thumbnail'}
						<span class="muted note">{t('contents.thumbnailOff')}</span>
					{/if}
				</label>
			{/each}
			<p class="muted note">{t('contents.what')}</p>
		</details>
	{/if}
	{#if queue}
		<label class="row">
			<input
				type="checkbox"
				checked={queue.alikeTitles}
				onchange={(event) => setAlike(event.currentTarget.checked)}
			/>
			<span>{t('downloads.alikeTitles')}</span>
			<span class="muted note">{t('downloads.alikeNote')}</span>
		</label>
	{/if}
{/snippet}

<div class="downloads">
	<header class="head">
		<h1>{t('nav.downloads')}</h1>
	</header>

	<p class="muted what">{t('downloads.intro')}</p>
	<p class="muted what">{t('downloads.rights')}</p>

	<section class="programs">
		<h2 class="label">{t('downloads.needs')}</h2>
		<p class="muted note">{t('downloads.needsWhat')}</p>

		{#if programs.length === 0}
			<p class="muted note">{t('downloads.reading')}</p>
		{/if}

		<ul class="list">
			{#each programs as program (program.key)}
				<li class="program" class:missing={program.required && !program.present}>
					<span class="name">{program.key}</span>

					{#if program.present}
						<span class="state ok">{t('programs.installed')}</span>
						<span class="muted where">
							{t(WHERE[program.from ?? 'system'] ?? 'programs.fromSystem')}
							{#if program.version}· <span class="numeric">{program.version}</span>{/if}
						</span>
						{#if program.from === 'systemAnyway'}
							<p class="muted note anyway">{t('programs.systemAnywayWhat')}</p>
						{/if}
					{:else}
						<span class="state" class:fault-text={program.required}>
							{t('programs.missing')}
						</span>
						<span class="muted where">
							{#if program.installable}
								{t('downloads.fromRelease')}
								<span class="numeric">· {size(program.aboutBytes)}</span>
							{:else}
								{t('downloads.installYourself')}
							{/if}
						</span>
					{/if}

					<span class="action">
						{#if program.installable}
							<button
								type="button"
								class="btn"
								disabled={busy}
								onclick={() => install(program.key)}
							>
								{program.present ? t('downloads.update') : t('downloads.agree')}
							</button>
						{/if}
					</span>

					{#if program.url}
						<span class="source numeric muted ellipsis" title={program.url}>{program.url}</span>
					{/if}

					{#if program.key === 'deno' && !program.present}
						<!-- yt-dlp's own warning about a missing runtime never
						     reaches the window (Onsa runs it with no warnings),
						     so this is where the listener is told. -->
						<p class="note anyway caution-text">{t('downloads.denoWhat')}</p>
					{/if}

					{#if !program.installable && !program.present}
						<span class="source muted">{t('downloads.ffmpegWhere')}</span>
						<!-- Onsa cannot fetch this one yet, so the next thing
						     needed is the page it comes from. -->
						<span class="action">
							<button
								type="button"
								class="btn"
								onclick={() => programOpenPage(program.key)}
							>
								{t('programs.openPage')}
							</button>
						</span>
						<span class="source numeric muted ellipsis" title={program.page}>
							{program.page}
						</span>
						{#if program.systemPackage}
							<span class="source muted">
								{t('programs.distroPackage', { name: program.systemPackage })}
							</span>
						{/if}
					{/if}

					{#if progress && progress.key === program.key && !progress.finished}
						<!-- Until the far end says how large it is there is nothing
						     to fill, and a full bar would read as finished. The
						     count beside it carries the news in the meantime. -->
						<span class="bar" aria-hidden="true">
							<span
								class="fill"
								style:width={progress.total
									? `${Math.round((progress.done / progress.total) * 100)}%`
									: '0%'}
							></span>
						</span>
						<span class="numeric muted done">
							{size(progress.done)}{progress.total ? ` / ${size(progress.total)}` : ''}
						</span>
						<button type="button" class="btn" onclick={() => binaryStop()}>
							{t('downloads.stop')}
						</button>
					{/if}
				</li>
			{/each}
		</ul>

		<label class="row">
			<input
				type="checkbox"
				checked={useSystem}
				onchange={(event) => toggleSystem(event.currentTarget.checked)}
			/>
			<span>{t('downloads.useSystem')}</span>
		</label>
		<p class="muted note">{t('downloads.useSystemWhat')}</p>

		{#if installTrouble}
			<p class="fault-text note">
				{t(WHY[installTrouble.code] ?? 'downloads.unreachable')}
			</p>
			{#if installTrouble.code !== 'stopped'}
				<!-- Onsa could not install it, whatever the reason, so the page
				     it comes from is the next step (SPEC section 7.1). A fetch the
				     listener stopped is not a failure, and offers nothing. -->
				{@const gone = installTrouble.key}
				<div class="row">
					<button type="button" class="btn" onclick={() => programOpenPage(gone)}>
						{t('programs.openPage')}
					</button>
				</div>
			{/if}
			{#if installTrouble.said}
				<details class="detail">
					<summary>{t('downloads.seeDetail')}</summary>
					<p class="numeric said">{installTrouble.said}</p>
				</details>
			{/if}
		{/if}
		{#if failure}<p class="fault-text note">{t(failure)}</p>{/if}
	</section>

	{#if ready && mix.state?.on}
		<div class="tabs" role="tablist">
			<button
				type="button"
				class="tab label"
				role="tab"
				aria-selected={mix.tab === 'fetch'}
				onclick={() => (mix.tab = 'fetch')}>{t('downloads.tabFetch')}</button
			>
			<button
				type="button"
				class="tab label"
				role="tab"
				aria-selected={mix.tab === 'mix'}
				onclick={() => (mix.tab = 'mix')}>{t('downloads.tabMix')}</button
			>
		</div>
	{/if}

	{#if ready && mix.state?.on && mix.tab === 'mix'}
		<section class="fetch">
			<div class="row">
				<button
					type="button"
					class="btn primary"
					disabled={mix.searching || pausedUntil !== null}
					onclick={() => mix.search(null)}
				>
					{mix.searching ? t('mix.searching') : t('mix.search')}
				</button>
				<span class="muted note grow">{t('mix.fromFavourites')}</span>
			</div>
			{#if pausedUntil}
				<p class="note caution-text">{t('mix.paused', { time: pausedUntil })}</p>
			{/if}
			{#if mix.trouble && !(mix.trouble.code === 'notABot' && pausedUntil)}
				<p class="fault-text note">
					{t(MIX_WHY[mix.trouble.code] ?? WHY[mix.trouble.code] ?? 'downloads.otherTrouble')}
				</p>
				{#if mix.trouble.said}
					<details class="detail">
						<summary>{t('downloads.seeDetail')}</summary>
						<p class="numeric said">{mix.trouble.said}</p>
					</details>
				{/if}
			{/if}

			{#each mix.state.groups as group (group.seedId)}
				<h2 class="label ellipsis" title={group.seed}>{t('mix.from', { seed: group.seed })}</h2>
				<ul class="items candidates">
					{#each group.entries as entry (entry.id)}
						<li class="item">
							<label class="take">
								<input
									type="checkbox"
									checked={mixPicked[entry.id] ?? false}
									onchange={(event) =>
										(mixPicked = { ...mixPicked, [entry.id]: event.currentTarget.checked })}
								/>
								<span class="ellipsis" title={entry.title}>{entry.title}</span>
							</label>
							<span class="numeric muted">{clock(entry.seconds)}</span>
							<span class="muted ellipsis by">{entry.channel ?? ''}</span>
						</li>
					{/each}
				</ul>
			{:else}
				{#if !mix.searching}<p class="muted note">{t('mix.nothing')}</p>{/if}
			{/each}

			{#if mix.state.groups.length > 0}
				{@render choices(mixChosen.length, takeMix, 'mix.take')}
				<div class="row">
					<button type="button" class="btn" disabled={mixChosen.length === 0} onclick={ignoreMix}>
						{t('mix.ignore')}
					</button>
				</div>
				<p class="muted note">{t('mix.ignoreWhat')}</p>
			{/if}
			{#if failure}<p class="fault-text note">{t(failure)}</p>{/if}
		</section>
	{:else}
	<section class="fetch">
		<h2 class="label">{t('downloads.fromUrl')}</h2>

		{#if !ready}
			<p class="muted note">
				<Icon name="info" />
				{t('downloads.needYtDlp')}
			</p>
		{:else}
			<!-- Where finished files go, and SPEC section 7.3's question when
			     that is outside the library. -->
			<div class="row folder">
				<span class="label">{t('downloads.savedTo')}</span>
				<span class="numeric muted where grow">{queue?.folder ?? t('downloads.noFolderYet')}</span>
				<button type="button" class="btn" onclick={() => chooseFolder(false)}>
					{t('downloads.chooseFolder')}
				</button>
				{#if queue?.folderChosen}
					<button type="button" class="btn" onclick={() => chooseFolder(true)}>
						{t('downloads.folderDefault')}
					</button>
				{/if}
			</div>
			{#if askOutside}
				<div class="ask">
					<p class="note caution-text">{t('downloads.outsideAsk')}</p>
					<div class="row">
						<button type="button" class="btn primary" onclick={addOutputToLibrary}>
							{t('downloads.outsideAdd')}
						</button>
						<button type="button" class="btn" onclick={keepOutside}>
							{t('downloads.outsideKeep')}
						</button>
					</div>
				</div>
			{:else if queue?.folder && !queue.folderInLibrary}
				<p class="muted note">{t('downloads.outsideKept')}</p>
			{/if}

			{#if leftWaiting > 0}
				<div class="row">
					<p class="note">{t('downloads.leftWaiting', { n: leftWaiting })}</p>
					<button type="button" class="btn primary" onclick={resume}>
						{t('downloads.resume')}
					</button>
				</div>
			{/if}

			<div class="row">
				<input
					class="field grow numeric"
					type="text"
					placeholder={t('downloads.urlPlaceholder')}
					bind:value={url}
					onkeydown={(event) => {
						if (event.key === 'Enter') void lookAtUrl();
					}}
				/>
				<button type="button" class="btn" disabled={looking || url.trim() === ''} onclick={lookAtUrl}>
					{looking ? t('downloads.looking') : t('downloads.look')}
				</button>
			</div>

			{#if urlTrouble}
				<p class="fault-text note">{t(WHY[urlTrouble.code] ?? 'downloads.otherTrouble')}</p>
				{#if urlTrouble.said}
					<details class="detail">
						<summary>{t('downloads.seeDetail')}</summary>
						<p class="numeric said">{urlTrouble.said}</p>
					</details>
				{/if}
			{/if}

			{#if probe}
				<p class="title ellipsis" title={probe.title}>{probe.title}</p>

				<ul class="items candidates">
					{#each probe.entries as entry, index (entry.url)}
						<li class="item">
							<label class="take">
								<input
									type="checkbox"
									checked={picked[entry.url] ?? true}
									onchange={(event) =>
										(picked = { ...picked, [entry.url]: event.currentTarget.checked })}
								/>
								<span class="ellipsis">{index + 1}. {entry.title}</span>
							</label>
							<span class="numeric muted">{clock(entry.seconds)}</span>
							<span class="muted ellipsis by">{entry.uploader ?? ''}</span>
							{#if verdicts[entry.url]?.kind === 'have'}
								<span class="verdict have">{t('downloads.have')}</span>
							{:else if verdicts[entry.url]?.kind === 'back'}
								<span class="verdict">{t('downloads.back')}</span>
							{:else if verdicts[entry.url]?.kind === 'maybe'}
								{@const maybe = verdicts[entry.url] as { label: string }}
								<span class="verdict maybe ellipsis" title={maybe.label}>
									{t('downloads.maybe', { label: maybe.label })}
								</span>
							{/if}
						</li>
					{/each}
				</ul>

				<div class="row tally">
					<span class="numeric">
						{t('downloads.tally', { fresh: tally.fresh, have: tally.have, maybe: tally.maybe })}
					</span>
					{#if tally.have + tally.maybe > 0}
						<button
							type="button"
							class="btn"
							disabled={chosen.length === probe.entries.length}
							onclick={takeAll}>{t('downloads.takeAll')}</button
						>
					{/if}
				</div>

				{@render choices(chosen.length, startPicked)}
			{/if}

			{#if videos.last}
				<p class="note">{t('video.asked', { n: videos.last.queued })}</p>
				{#if videos.last.skipped.length > 0}
					<h2 class="label">{t('video.skippedHead', { n: videos.last.skipped.length })}</h2>
					<ul class="items queued">
						{#each videos.last.skipped as one (one.trackId)}
							<li class="item run">
								<span class="ellipsis">{one.title}</span>
								<span class="muted state">{t(SKIPPED[one.reason])}</span>
							</li>
						{/each}
					</ul>
				{/if}
			{/if}

			{#if queue && queue.items.length > 0}
				<h2 class="label">{t('downloads.queue')}</h2>
				{@const sum = queueSummary(queue.items)}
				{#if sum.running > 0 || sum.waiting > 0}
					<p class="numeric summary">
						{t('downloads.summary', { running: sum.running, waiting: sum.waiting })}{sum.fraction !==
						null
							? ` · ${Math.round(sum.fraction * 100)}%`
							: ''}{sum.speed ? ` · ${size(sum.speed)}/s` : ''}
					</p>
				{/if}
				<ul class="items queued">
					{#each queue.items as item (item.id)}
						<li class="item run" class:failed={item.state === 'failed'}>
							<span class="ellipsis">{item.title}</span>
							<span class="muted state"
								>{t(STATE[item.state])}{item.gotHeight
									? ` · ${t('downloads.gotHeight', { h: item.gotHeight })}`
									: ''}</span
							>
							{#if item.state === 'running'}
								<span class="bar" aria-hidden="true">
									<span
										class="fill"
										style:width={item.fraction ? `${Math.round(item.fraction * 100)}%` : '0%'}
									></span>
								</span>
								<span class="numeric muted rate">
									{[
										item.stage ? t(STAGE[item.stage]) : null,
										item.fraction !== null ? `${Math.round(item.fraction * 100)}%` : null,
										item.done !== null
											? item.total
												? `${size(item.done)} / ${size(item.total)}`
												: size(item.done)
											: null,
										item.speed ? `${size(item.speed)}/s` : null,
										item.eta ? t('downloads.left', { time: clock(item.eta) }) : null
									]
										.filter(Boolean)
										.join(' · ')}
								</span>
							{:else if item.failed}
								<!-- The reason in the listener's own language, and
								     yt-dlp's own sentence kept under it for whoever
								     looks into it. Neither is worth losing. -->
								<span class="fault-text state">
									{t(WHY[item.failed] ?? 'downloads.otherTrouble')}
								</span>
								{#if item.said}
									<details class="detail">
										<summary>{t('downloads.seeDetail')}</summary>
										<p class="numeric said">{item.said}</p>
									</details>
								{/if}
							{/if}
						</li>
					{/each}
				</ul>
				{#if queue.running}
					<div class="row">
						<button type="button" class="btn" onclick={() => downloadStop()}>
							{t('downloads.stopAll')}
						</button>
					</div>
				{/if}
			{/if}
		{/if}
	</section>
	{/if}

	{#if ready}
		<label class="row">
			<input
				type="checkbox"
				checked={mix.state?.on ?? false}
				onchange={(event) => toggleMix(event.currentTarget.checked)}
			/>
			<span>{t('mix.toggle')}</span>
		</label>
		<p class="muted what">{t('mix.toggleWhat')}</p>
	{/if}
</div>

<style>
	.tabs {
		display: flex;
		gap: 4px;
	}

	.tab {
		padding: 3px 8px;
		border: 0;
		border-radius: var(--onsa-radius-sm);
		background: none;
		font-size: 11px;
		cursor: pointer;
	}

	.tab:hover {
		color: var(--onsa-role-adjustable);
	}

	.tab[aria-selected='true'] {
		background: var(--onsa-surface-well);
		color: var(--onsa-role-active);
	}

	.downloads {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		height: 100%;
		padding: 14px 16px;
		overflow-y: auto;
		scrollbar-width: thin;
	}

	.head h1 {
		margin: 0;
		font-size: 15px;
		font-weight: 500;
		color: var(--onsa-text-primary);
	}

	.what,
	.note {
		margin: 0;
		font-size: 12px;
	}

	.programs,
	.fetch {
		display: grid;
		gap: 8px;
		padding: 12px 14px;
		border: var(--onsa-hairline) solid var(--onsa-surface-line);
		border-radius: var(--onsa-radius-sm);
		background: var(--onsa-surface-well);
	}

	h2 {
		margin: 0;
		font-size: 10.5px;
	}

	.list {
		display: grid;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.program {
		display: grid;
		grid-template-columns: minmax(0, auto) auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 8px 12px;
		min-width: 0;
		padding: 6px 8px;
		border-radius: var(--onsa-radius-sm);
		background: var(--onsa-surface-raised);
		font-size: 13px;
	}

	.program.missing {
		outline: var(--onsa-hairline) solid var(--onsa-role-caution);
	}

	.name {
		color: var(--onsa-text-primary);
		font-family: var(--onsa-font-numeric);
	}

	.state {
		font-size: 12px;
	}

	.state.ok {
		color: var(--onsa-role-active);
	}

	.where {
		font-size: 12px;
	}

	.source {
		grid-column: 1 / -1;
		font-size: 11px;
	}

	.bar {
		grid-column: 1 / -2;
		display: block;
		height: 5px;
		border-radius: 3px;
		background: var(--onsa-surface-well);
		overflow: hidden;
	}

	.summary {
		margin: 0 0 6px;
		font-size: 12px;
		color: var(--onsa-role-active);
	}

	.fill {
		display: block;
		height: 100%;
		background: var(--onsa-role-active);
		transition: width var(--onsa-motion-fast) var(--onsa-ease);
	}

	.done {
		font-size: 11px;
	}

	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.inline {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.grow {
		flex: 1 1 260px;
		min-width: 0;
	}

	.title {
		margin: 0;
		font-size: 13px;
		color: var(--onsa-text-primary);
	}

	.items {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 2px;
		width: 100%;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.item {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto minmax(0, 0.6fr);
		align-items: center;
		gap: 10px;
		min-width: 0;
		padding: 3px 8px;
		border-radius: var(--onsa-radius-sm);
		background: var(--onsa-surface-raised);
		font-size: 12px;
	}

	/* A program's own sentence, which is longer than a word. */
	.detail {
		grid-column: 1 / -1;
		font-size: 12px;
	}

	.detail summary {
		color: var(--onsa-role-adjustable);
		cursor: pointer;
	}

	.detail p {
		margin: 4px 0 0;
		color: var(--onsa-text-secondary);
		overflow-wrap: anywhere;
	}

	.anyway {
		grid-column: 1 / -1;
		margin: 2px 0 0;
	}

	.caution-text {
		color: var(--onsa-role-caution);
	}

	.grow {
		flex: 1 1 auto;
		min-width: 0;
	}

	.ask {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.said {
		grid-column: 1 / -1;
		font-size: 11.5px;
		overflow-wrap: anywhere;
	}

	.item.run {
		grid-template-columns: minmax(0, 1fr) auto minmax(60px, 0.8fr) auto;
	}

	.item.failed {
		outline: var(--onsa-hairline) solid var(--onsa-role-clip);
	}

	/* What the library already has, on its own line under the entry. */
	.verdict {
		grid-column: 1 / -1;
		padding-left: 22px;
		color: var(--onsa-role-label);
		font-size: 11.5px;
	}

	.verdict.have {
		color: var(--onsa-role-active);
	}

	.verdict.maybe {
		color: var(--onsa-role-caution);
	}

	.tally {
		align-items: center;
		gap: 10px;
		font-size: 12px;
	}

	.take {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.state,
	.rate,
	.by {
		font-size: 11.5px;
	}

	/* A path is long, and the end of it is what tells it apart. */
	.where {
		overflow-wrap: anywhere;
	}

	.fetch :global(svg) {
		width: 13px;
		height: 13px;
		vertical-align: -2px;
	}

	@container content (max-width: 720px) {
		.program {
			grid-template-columns: minmax(0, 1fr) auto;
		}

		.where {
			grid-column: 1 / -1;
		}
	}
</style>
