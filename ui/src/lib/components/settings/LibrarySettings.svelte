<!--
	Library folders: add one, let one go, follow one that moved, leave a
	subfolder out of scanning, rescan, see the last scan — and say so when a
	folder is not where it was put any more (SPEC section 15).
-->
<script lang="ts">
	import {
		addFolder,
		excludeFolder,
		exclusions,
		failureKey,
		featuresProgress,
		type FeaturesProgress,
		includeFolder,
		joinedArtists,
		setJoinedArtists,
		libraryFolders,
		missingTracks,
		moveFolder,
		onPhone,
		phoneMusic,
		phoneMusicAsk,
		phoneVideoFolders,
		phoneVideoFolderSet,
		type VideoFolders,
		phoneMusicSettings,
		pickAnyFolder,
		pickFolder,
		removeFolder,
		rescan,
		type Exclusion,
		type LibraryFolder,
		type PhoneMusic
	} from '$lib/backend';
	import { t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import { library, scanSummary } from '$lib/library.svelte';
	import Confirm from '../Confirm.svelte';
	import MissingSongs from '../MissingSongs.svelte';

	let folders = $state<LibraryFolder[]>([]);
	let outOfScan = $state<Exclusion[]>([]);
	/** Songs measured for taste and mood (M19); null until known. */
	let measured = $state<FeaturesProgress | null>(null);
	let failure = $state<MessageKey | null>(null);
	/** The folder somebody is being asked about letting go, if any. */
	let letting = $state<string | null>(null);

	/** How often the disk is asked again while this page is open. */
	const AGAIN = 4000;

	function read(): void {
		libraryFolders()
			.then((list) => (folders = list))
			.catch((error) => (failure = failureKey(error)));
		exclusions()
			.then((list) => (outOfScan = list))
			.catch((error) => (failure = failureKey(error)));
		featuresProgress()
			.then((progress) => (measured = progress))
			.catch((error) => (failure = failureKey(error)));
	}

	$effect(() => {
		void library.version;
		read();
	});

	/** Songs marked missing, read when the library changes (not every few seconds: each is asked of the disk). */
	let missing = $state(0);
	let clearing = $state(false);
	$effect(() => {
		void library.version;
		if (library.scan.running) return;
		missingTracks()
			.then((list) => (missing = list.length))
			.catch((error) => (failure = failureKey(error)));
	});

	// A drive can be pulled out while this page is on screen, and nothing
	// in the library changes when it happens — so the disk is asked again
	// every few seconds for as long as somebody is looking at this page.
	$effect(() => {
		const timer = setInterval(read, AGAIN);
		return () => clearInterval(timer);
	});

	const gone = $derived(folders.filter((one) => !one.present));

	/** The phone's own Music folder (SPEC §15 A5); null until known. */
	let music = $state<PhoneMusic | null>(null);
	/** Asked once on this page and still refused: the way left is the settings. */
	let refused = $state(false);
	const musicAdded = $derived(
		music !== null && folders.some((one) => one.name === music!.folder)
	);

	$effect(() => {
		if (!onPhone) return;
		// Read again when Onsa comes back from the system settings.
		const look = () => {
			if (document.visibilityState === 'visible')
				phoneMusic()
					.then((state) => (music = state))
					.catch((error) => (failure = failureKey(error)));
		};
		look();
		document.addEventListener('visibilitychange', look);
		return () => document.removeEventListener('visibilitychange', look);
	});

	/** Music videos on the phone (decision 2026-12-12). */
	let videoFolders = $state<VideoFolders | null>(null);
	let pickingVideoFolder = $state(false);

	$effect(() => {
		if (!onPhone || !music?.videos) return;
		phoneVideoFolders()
			.then((state) => (videoFolders = state))
			.catch((error) => (failure = failureKey(error)));
	});

	const setVideoFolder = (folder: string, read: boolean) =>
		guard(async () => {
			videoFolders = await phoneVideoFolderSet(folder, read);
			pickingVideoFolder = false;
		});

	const askMusic = () =>
		guard(async () => {
			music = await phoneMusicAsk();
			refused = !music.granted;
		});

	/** Runs something that changes the folders, and keeps the failure. */
	async function guard(work: () => Promise<unknown>): Promise<void> {
		try {
			await work();
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
		read();
	}

	const add = () =>
		guard(async () => {
			const picked = await pickFolder(t('firstRun.dialogTitle'));
			if (picked) await addFolder(picked);
		});

	const followMoved = (from: string) =>
		guard(async () => {
			const picked = await pickAnyFolder(t('librarySettings.movedDialog'));
			if (picked) await moveFolder(from, picked);
		});

	const leaveOut = () =>
		guard(async () => {
			const picked = await pickAnyFolder(t('librarySettings.excludeDialog'));
			if (picked) await excludeFolder(picked);
		});

	/** Artist names kept whole, one per line, as typed. */
	let joined = $state('');
	let joinedSaved = $state(false);
	joinedArtists()
		.then((names) => (joined = names.join('\n')))
		.catch((error) => (failure = failureKey(error)));
	const saveJoined = () =>
		guard(async () => {
			await setJoinedArtists(joined.split('\n'));
			joinedSaved = true;
		});

	const lookAgain = (path: string) => guard(() => includeFolder(path));

	function letGo(path: string): void {
		letting = null;
		void guard(() => removeFolder(path));
	}
</script>

<div class="page">
	<section>
		<h2 class="label">{t('librarySettings.folders')}</h2>
		<ul>
			{#each folders as folder (folder.name)}
				<li class:gone={!folder.present}>
					<span class="ellipsis numeric">{folder.name}</span>
					{#if folder.present}
						<span class="muted numeric">{t('library.tracks', { n: folder.trackCount })}</span>
					{:else}
						<span class="caution-text numeric">{t('librarySettings.folderGone')}</span>
					{/if}
					<span class="row-actions">
						{#if !onPhone}
							<button
								type="button"
								class="link"
								disabled={library.scan.running}
								onclick={() => followMoved(folder.name)}
							>
								{t('librarySettings.moved')}
							</button>
						{/if}
						<button
							type="button"
							class="link caution-text"
							disabled={library.scan.running}
							onclick={() => (letting = folder.name)}
						>
							{t('librarySettings.stopUsing')}
						</button>
					</span>
				</li>
			{/each}
		</ul>

		{#if gone.length > 0}
			<p class="note caution-text">{t('librarySettings.goneWhat', { n: gone.length })}</p>
			<p class="note muted">{t('librarySettings.goneNothingLost')}</p>
			<p class="note muted">{t('librarySettings.movedWhat')}</p>
		{/if}
		<div class="actions">
			{#if !onPhone}
				<button type="button" class="btn" disabled={library.scan.running} onclick={add}>
					{t('librarySettings.add')}
				</button>
			{/if}
			<button
				type="button"
				class="btn"
				disabled={library.scan.running}
				onclick={() => rescan().catch((error) => (failure = failureKey(error)))}
			>
				{t('librarySettings.rescan')}
			</button>
		</div>
		<p class="note numeric">{scanSummary()}</p>
		{#if missing > 0 && !library.scan.running}
			<p class="note caution-text">{t('librarySettings.missing', { n: missing })}</p>
			<div class="actions">
				<button type="button" class="btn" onclick={() => (clearing = true)}>
					{t('librarySettings.clearMissing')}
				</button>
			</div>
		{/if}
		{#if failure}<p class="note fault-text">{t(failure)}</p>{/if}
	</section>

	{#if onPhone && music}
		<section>
			<h2 class="label">{t('phoneMusic.title')}</h2>
			{#if music.granted && musicAdded}
				<p class="note">{t('phoneMusic.reading')}</p>
				<p class="note muted">{t('phoneMusic.readOnly')}</p>
				<h3 class="label">{t('phoneVideos.title')}</h3>
				{#if !music.videos}
					<p class="note muted">{t('phoneVideos.what')}</p>
					<div class="actions">
						<button type="button" class="btn" onclick={askMusic}>{t('phoneVideos.allow')}</button>
					</div>
				{:else if videoFolders}
					<p class="note muted">{t('phoneVideos.always')}</p>
					{#if videoFolders.added.length > 0}
						<ul>
							{#each videoFolders.added as folder (folder)}
								<li>
									<span class="ellipsis numeric">{folder}</span>
									<span></span>
									<span class="row-actions">
										<button
											type="button"
											class="link"
											disabled={library.scan.running}
											onclick={() => setVideoFolder(folder, false)}
										>
											{t('phoneVideos.remove')}
										</button>
									</span>
								</li>
							{/each}
						</ul>
					{/if}
					{#if pickingVideoFolder}
						{#if videoFolders.others.length === 0}
							<p class="note muted">{t('phoneVideos.noOthers')}</p>
						{:else}
							<ul>
								{#each videoFolders.others as folder (folder)}
									<li>
										<span class="ellipsis numeric">{folder}</span>
										<span></span>
										<span class="row-actions">
											<button
												type="button"
												class="link"
												disabled={library.scan.running}
												onclick={() => setVideoFolder(folder, true)}
											>
												{t('phoneVideos.add')}
											</button>
										</span>
									</li>
								{/each}
							</ul>
						{/if}
					{:else}
						<div class="actions">
							<button type="button" class="btn" onclick={() => (pickingVideoFolder = true)}>
								{t('phoneVideos.addFolder')}
							</button>
						</div>
					{/if}
				{/if}
			{:else if music.granted}
				<p class="note muted">{t('phoneMusic.what')}</p>
				<div class="actions">
					<button type="button" class="btn" disabled={library.scan.running} onclick={askMusic}>
						{t('phoneMusic.add')}
					</button>
				</div>
			{:else}
				<p class="note muted">{t('phoneMusic.what')}</p>
				{#if refused}
					<p class="note caution-text">{t('phoneMusic.refused')}</p>
				{/if}
				<div class="actions">
					<button type="button" class="btn" onclick={askMusic}>{t('phoneMusic.allow')}</button>
					{#if refused}
						<button
							type="button"
							class="btn"
							onclick={() => phoneMusicSettings().catch((error) => (failure = failureKey(error)))}
						>
							{t('phoneMusic.settings')}
						</button>
					{/if}
				</div>
			{/if}
		</section>
	{/if}

	<section>
		<h2 class="label">{t('librarySettings.excluded')}</h2>
		<p class="note muted">{t('librarySettings.excludedWhat')}</p>
		{#if outOfScan.length === 0}
			<p class="note muted">{t('librarySettings.excludedNone')}</p>
		{:else}
			<ul>
				{#each outOfScan as one (one.path)}
					<li class:gone={!one.present}>
						<span class="ellipsis numeric">{one.path}</span>
						{#if !one.present}
							<span class="caution-text numeric">{t('librarySettings.folderGone')}</span>
						{:else}
							<span></span>
						{/if}
						<span class="row-actions">
							<button
								type="button"
								class="link"
								disabled={library.scan.running}
								onclick={() => lookAgain(one.path)}
							>
								{t('librarySettings.lookAgain')}
							</button>
						</span>
					</li>
				{/each}
			</ul>
		{/if}
		<div class="actions">
			{#if !onPhone}
				<button
					type="button"
					class="btn"
					disabled={library.scan.running}
					onclick={leaveOut}
				>
					{t('librarySettings.excludeAdd')}
				</button>
			{/if}
		</div>
	</section>

	<section>
		<h2 class="label">{t('joinedArtists.title')}</h2>
		<p class="note muted">{t('joinedArtists.what')}</p>
		<textarea
			class="field joined"
			rows="6"
			bind:value={joined}
			oninput={() => (joinedSaved = false)}
			aria-label={t('joinedArtists.title')}
		></textarea>
		<div class="actions">
			<button type="button" class="btn" onclick={saveJoined}>{t('joinedArtists.save')}</button>
			{#if joinedSaved}<span class="note muted">{t('joinedArtists.saved')}</span>{/if}
		</div>
	</section>

	{#if measured}
		<section>
			<h2 class="label">{t('features.title')}</h2>
			<p class="numeric">
				{t('features.progress', { done: measured.done, total: measured.total })}
			</p>
			<p class="note muted">{t(onPhone ? 'features.whatPhone' : 'features.what')}</p>
		</section>
	{/if}
</div>

{#if clearing}
	<MissingSongs onclose={() => (clearing = false)} />
{/if}

{#if letting}
	<Confirm
		title={t('librarySettings.stopTitle')}
		message={onPhone
			? t('librarySettings.stopWhat', { folder: letting })
			: `${t('librarySettings.stopWhat', { folder: letting })} ${t('librarySettings.stopMoved')}`}
		confirm={t('librarySettings.stopConfirm')}
		onconfirm={() => letGo(letting ?? '')}
		oncancel={() => (letting = null)}
	/>
{/if}

<style>
	@import './settings.css';

	ul {
		display: grid;
		gap: 4px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto auto;
		align-items: baseline;
		gap: 12px;
		font-size: 13px;
	}

	li.gone .numeric:first-child {
		color: var(--onsa-role-caution);
	}

	.row-actions {
		display: flex;
		gap: 12px;
		white-space: nowrap;
	}

	.link {
		border: 0;
		background: none;
		padding: 0;
		font: inherit;
		color: var(--onsa-text-secondary);
		cursor: pointer;
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.link:hover:not(:disabled) {
		color: var(--onsa-text-primary);
	}

	.link:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.caution-text {
		color: var(--onsa-role-caution);
	}

	.joined {
		width: 100%;
		box-sizing: border-box;
		resize: vertical;
	}
</style>
