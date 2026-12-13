<!--
	Sync between a laptop and a phone over the local Wi-Fi (SPEC section 15,
	A4). On the laptop: let phones sync, show a pairing code, forget a phone.
	On the phone: find or type the laptop, pair, sync, and answer the
	question a sync asks before removing many songs.
-->
<script lang="ts">
	import {
		EVENTS,
		failureKey,
		on,
		onPhone,
		syncDeviceForget,
		syncErrorKey,
		syncFind,
		syncPairScan,
		syncForgetLaptop,
		syncLaptopEnable,
		syncLaptopState,
		syncPair,
		syncPairStart,
		syncPairStop,
		syncPhoneState,
		syncStart,
		syncStop,
		syncSetVideos,
		syncVideoEstimate,
		type FoundLaptop,
		type LaptopSync,
		type PhoneSync,
		type SyncDevice,
		type SyncRemoval,
		type SyncReport,
		type VideoCount
	} from '$lib/backend';
	import { size } from '$lib/format';
	import { currentLocale, t } from '$lib/i18n/index.svelte';
	import type { MessageKey } from '$lib/i18n/dictionary';
	import Confirm from '../Confirm.svelte';
	import Modal from '../Modal.svelte';

	let failure = $state<MessageKey | null>(null);

	function when(stamp: number): string {
		return new Date(stamp).toLocaleString(currentLocale() === 'id' ? 'id-ID' : 'en-GB');
	}

	async function guard(work: () => Promise<void>): Promise<void> {
		try {
			await work();
			failure = null;
		} catch (error) {
			failure = failureKey(error);
		}
	}

	// ---- The laptop ----

	let laptop = $state<LaptopSync | null>(null);
	let forgetting = $state<SyncDevice | null>(null);

	const readLaptop = () =>
		guard(async () => {
			laptop = await syncLaptopState();
		});

	$effect(() => {
		if (onPhone) return;
		void readLaptop();
		const stop = on(EVENTS.syncLaptop, () => void readLaptop());
		return () => void stop.then((unlisten) => unlisten());
	});

	// The code's time runs out on screen.
	$effect(() => {
		if (onPhone || !laptop?.pairing) return;
		const timer = setInterval(() => void readLaptop(), 1000);
		return () => clearInterval(timer);
	});

	function minutes(seconds: number): string {
		const m = Math.floor(seconds / 60);
		const s = seconds % 60;
		return `${m}:${String(s).padStart(2, '0')}`;
	}

	/** One square per dark module of the QR code. */
	function qrPath(rows: string[]): string {
		let d = '';
		rows.forEach((row, y) => {
			for (let x = 0; x < row.length; x++) if (row[x] === '1') d += `M${x} ${y}h1v1h-1z`;
		});
		return d;
	}

	// ---- The phone ----

	let phone = $state<PhoneSync | null>(null);
	let report = $state<SyncReport | null>(null);
	let found = $state<FoundLaptop[] | null>(null);
	let looking = $state(false);
	let address = $state('');
	let code = $state('');
	let pairing = $state(false);
	let forgettingLaptop = $state(false);

	const readPhone = () =>
		guard(async () => {
			phone = await syncPhoneState();
			report = phone.sync;
		});

	$effect(() => {
		if (!onPhone) return;
		void readPhone();
		const stop = on<SyncReport>(EVENTS.syncProgress, (next) => {
			report = next;
			if (!next.running) void readPhone();
		});
		return () => void stop.then((unlisten) => unlisten());
	});

	const find = () =>
		guard(async () => {
			looking = true;
			try {
				found = await syncFind();
				if (found.length === 1 && !address) address = found[0]!.address;
			} finally {
				looking = false;
			}
		});

	/** Pairs by the laptop's QR code; backing out of the camera changes nothing. */
	const scan = () =>
		guard(async () => {
			pairing = true;
			try {
				phone = await syncPairScan();
			} finally {
				pairing = false;
			}
		});

	const pair = () =>
		guard(async () => {
			pairing = true;
			try {
				phone = await syncPair(address.trim(), code.trim());
				code = '';
				found = null;
			} finally {
				pairing = false;
			}
		});

	const start = (removal: SyncRemoval) =>
		guard(async () => {
			await syncStart(removal);
			report = {
				running: true,
				progress: { filesDone: 0, files: 0, bytesDone: 0, bytes: 0 },
				outcome: null,
				error: null
			};
		});

	const asking = $derived(
		report && !report.running && report.outcome?.kind === 'askRemoval' ? report.outcome : null
	);

	function answer(removal: SyncRemoval | null): void {
		if (report) report = { ...report, outcome: null };
		if (removal) void start(removal);
	}

	// ---- Videos on the phone (decision 7C) ----

	/** Turning on: what it would fetch, once the laptop says; null while asking. */
	let videoOn = $state<{ estimate: VideoCount | null; failed: boolean } | null>(null);
	/** Turning off with videos here: whether to take them off too. */
	let videoOff = $state(false);

	function switchVideos(on: boolean): void {
		if (on) {
			videoOn = { estimate: null, failed: false };
			syncVideoEstimate()
				.then((estimate) => videoOn && (videoOn = { estimate, failed: false }))
				.catch(() => videoOn && (videoOn = { estimate: null, failed: true }));
		} else if ((phone?.videosHere.count ?? 0) > 0) {
			videoOff = true;
		} else {
			void setVideos(false, false);
		}
	}

	const setVideos = (on: boolean, remove: boolean) =>
		guard(async () => {
			videoOn = null;
			videoOff = false;
			phone = await syncSetVideos(on, remove);
		});
</script>

<div class="page">
	{#if !onPhone}
		<section>
			<h2 class="label">{t('sync.laptopTitle')}</h2>
			<label class="row">
				<input
					type="checkbox"
					checked={laptop?.enabled ?? false}
					onchange={(event) => {
						const on = event.currentTarget.checked;
						void guard(async () => {
							laptop = await syncLaptopEnable(on);
						});
					}}
				/>
				<span>{t('sync.laptopEnable')}</span>
			</label>
			<p class="note muted">{t('sync.laptopHint')}</p>
			{#if laptop?.failed}
				<p class="note caution-text">{t('sync.laptopFailed')}</p>
			{/if}
		</section>

		{#if laptop?.enabled && !laptop.failed}
			<section>
				<h2 class="label">{t('sync.pairTitle')}</h2>
				<div class="field-row">
					<span>{t('sync.laptopName')}</span>
					<span class="numeric">{laptop.name}</span>
				</div>
				<div class="field-row">
					<span>{t('sync.laptopAddress')}</span>
					<span class="numeric">{laptop.address ?? ''}</span>
				</div>
				{#if laptop.pairing}
					{#if laptop.qr}
						<!-- Scanned by the phone: address, code and a one-time secret. -->
						<svg
							class="qr"
							viewBox="-4 -4 {laptop.qr.length + 8} {laptop.qr.length + 8}"
							role="img"
							aria-label={t('sync.qrLabel')}
							shape-rendering="crispEdges"
						>
							<rect class="qr-ground" x="-4" y="-4" width={laptop.qr.length + 8} height={laptop.qr.length + 8} />
							<path class="qr-ink" d={qrPath(laptop.qr)} />
						</svg>
						<p class="note muted">{t('sync.qrHint')}</p>
					{/if}
					<p class="code numeric" aria-live="polite">{laptop.pairing.code}</p>
					<p class="note muted">
						{t('sync.pairCodeHint', { time: minutes(laptop.pairing.secondsLeft) })}
					</p>
					<div class="actions">
						<button
							type="button"
							class="btn"
							onclick={() =>
								guard(async () => {
									laptop = await syncPairStop();
								})}>{t('sync.pairCancel')}</button
						>
					</div>
				{:else}
					<p class="note muted">{t('sync.pairHint')}</p>
					<div class="actions">
						<button
							type="button"
							class="btn"
							onclick={() =>
								guard(async () => {
									laptop = await syncPairStart();
								})}>{t('sync.pairStart')}</button
						>
					</div>
				{/if}
			</section>
		{/if}

		<section>
			<h2 class="label">{t('sync.devices')}</h2>
			{#if !laptop || laptop.devices.length === 0}
				<p class="note muted">{t('sync.devicesNone')}</p>
			{:else}
				<ul>
					{#each laptop.devices as device (device.id)}
						<li>
							<span class="ellipsis">{device.name}</span>
							<span class="muted numeric">
								{device.lastSync
									? t('sync.lastSync', { when: when(device.lastSync) })
									: t('sync.neverSynced')}
							</span>
							<button
								type="button"
								class="link caution-text"
								onclick={() => (forgetting = device)}>{t('sync.forget')}</button
							>
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{:else if !phone?.laptop}
		<section>
			<h2 class="label">{t('sync.phonePairTitle')}</h2>
			<div class="actions">
				<button type="button" class="btn" disabled={pairing} onclick={scan}
					>{t('sync.scanQr')}</button
				>
			</div>
			<p class="note muted">{t('sync.phonePairHint')}</p>
			<div class="actions">
				<button type="button" class="btn" disabled={looking} onclick={find}>
					{looking ? t('sync.finding') : t('sync.find')}
				</button>
			</div>
			{#if found}
				{#if found.length === 0}
					<p class="note muted">{t('sync.foundNone')}</p>
				{:else}
					<ul>
						{#each found as one (one.address)}
							<li>
								<span class="ellipsis">{one.name}</span>
								<span class="muted numeric">{one.address}</span>
								<button type="button" class="link" onclick={() => (address = one.address)}
									>{t('sync.choose')}</button
								>
							</li>
						{/each}
					</ul>
				{/if}
			{/if}
			<label class="row stack">
				<span>{t('sync.address')}</span>
				<input
					class="field numeric"
					type="text"
					inputmode="url"
					autocomplete="off"
					spellcheck="false"
					placeholder="192.168.1.10"
					bind:value={address}
				/>
			</label>
			<label class="row stack">
				<span>{t('sync.code')}</span>
				<input
					class="field numeric code-field"
					type="text"
					inputmode="numeric"
					autocomplete="one-time-code"
					maxlength="6"
					bind:value={code}
				/>
			</label>
			<div class="actions">
				<button
					type="button"
					class="btn"
					disabled={pairing || !address.trim() || code.trim().length !== 6}
					onclick={pair}>{t('sync.pair')}</button
				>
			</div>
		</section>
	{:else}
		<section>
			<h2 class="label">{t('sync.phoneTitle')}</h2>
			<div class="field-row">
				<span>{t('sync.laptop')}</span>
				<span class="ellipsis">{phone.laptop.name}</span>
			</div>
			<div class="field-row">
				<span>{t('sync.laptopAddress')}</span>
				<span class="numeric">{phone.laptop.address}</span>
			</div>
			<p class="note muted numeric">
				{phone.laptop.lastSync
					? t('sync.lastSync', { when: when(phone.laptop.lastSync) })
					: t('sync.neverSynced')}
			</p>
			<label class="row">
				<input
					type="checkbox"
					checked={phone.videos}
					disabled={report?.running}
					onchange={(event) => {
						const on = event.currentTarget.checked;
						// Stays as it was until the question below is answered.
						event.currentTarget.checked = !on;
						switchVideos(on);
					}}
				/>
				<span>{t('sync.videos')}</span>
			</label>
			<p class="note muted">{t('sync.videosHint')}</p>
			<div class="actions">
				{#if report?.running}
					<button type="button" class="btn" onclick={() => guard(syncStop)}>{t('sync.stop')}</button>
				{:else}
					<button type="button" class="btn" onclick={() => start('ask')}>{t('sync.now')}</button>
				{/if}
			</div>
			{#if report?.running}
				<progress
					max={Math.max(report.progress.bytes, 1)}
					value={report.progress.bytesDone}
					aria-label={t('sync.progressLabel')}
				></progress>
				<p class="note numeric">
					{t('sync.progress', {
						done: report.progress.filesDone,
						files: report.progress.files,
						bytes: `${size(report.progress.bytesDone)} / ${size(report.progress.bytes)}`
					})}
				</p>
			{:else if report?.outcome?.kind === 'done'}
				<p class="note">
					{t('sync.done', {
						fetched: report.outcome.fetched,
						moved: report.outcome.moved,
						removed: report.outcome.removed
					})}
				</p>
				{#if report.outcome.changed > 0}
					<p class="note muted">{t('sync.changedLater', { n: report.outcome.changed })}</p>
				{/if}
			{:else if report?.error}
				<p class="note fault-text">{t(syncErrorKey(report.error))}</p>
			{/if}
			<p class="note muted">{t('sync.phoneHint')}</p>
			<div class="actions">
				<button
					type="button"
					class="link caution-text"
					disabled={report?.running}
					onclick={() => (forgettingLaptop = true)}>{t('sync.forgetLaptop')}</button
				>
			</div>
		</section>
	{/if}
	{#if failure}<p class="note fault-text">{t(failure)}</p>{/if}
</div>

{#if forgetting}
	<Confirm
		title={t('sync.forgetTitle')}
		message={t('sync.forgetWhat', { name: forgetting.name })}
		confirm={t('sync.forget')}
		onconfirm={() => {
			const id = forgetting?.id ?? '';
			forgetting = null;
			void guard(async () => {
				laptop = await syncDeviceForget(id);
			});
		}}
		oncancel={() => (forgetting = null)}
	/>
{/if}

{#if forgettingLaptop}
	<Confirm
		title={t('sync.forgetLaptopTitle')}
		message={t('sync.forgetLaptopWhat')}
		confirm={t('sync.forgetLaptop')}
		onconfirm={() => {
			forgettingLaptop = false;
			void guard(async () => {
				phone = await syncForgetLaptop();
				report = null;
			});
		}}
		oncancel={() => (forgettingLaptop = false)}
	/>
{/if}

{#if videoOn}
	<Modal title={t('sync.videosOnTitle')} onclose={() => (videoOn = null)}>
		<p class="message numeric">
			{#if videoOn.estimate}
				{t('sync.videosEstimate', {
					n: videoOn.estimate.count,
					bytes: size(videoOn.estimate.bytes)
				})}
			{:else if videoOn.failed}
				{t('sync.videosNoEstimate')}
			{:else}
				{t('sync.videosEstimating')}
			{/if}
		</p>
		{#snippet footer()}
			<button type="button" class="btn" onclick={() => (videoOn = null)}>{t('sync.videosCancel')}</button>
			<button
				type="button"
				class="btn"
				disabled={!videoOn?.estimate && !videoOn?.failed}
				onclick={() => setVideos(true, false)}>{t('sync.videosTurnOn')}</button
			>
		{/snippet}
	</Modal>
{/if}

{#if videoOff && phone}
	<Modal title={t('sync.videosOffTitle')} onclose={() => (videoOff = false)}>
		<p class="message numeric">
			{t('sync.videosOffWhat', { n: phone.videosHere.count, bytes: size(phone.videosHere.bytes) })}
		</p>
		{#snippet footer()}
			<button type="button" class="btn" onclick={() => setVideos(false, false)}
				>{t('sync.videosKeep')}</button
			>
			<button type="button" class="btn caution" onclick={() => setVideos(false, true)}
				>{t('sync.videosRemove')}</button
			>
		{/snippet}
	</Modal>
{/if}

{#if asking}
	<Modal title={t('sync.askTitle')} onclose={() => answer(null)}>
		<p class="message">{t('sync.askWhat', { songs: asking.songs, of: asking.of })}</p>
		<p class="message muted">{t('sync.askWhy')}</p>
		{#snippet footer()}
			<button type="button" class="btn" onclick={() => answer('keep')}>{t('sync.askKeep')}</button>
			<button type="button" class="btn caution" onclick={() => answer('allow')}
				>{t('sync.askRemove')}</button
			>
		{/snippet}
	</Modal>
{/if}

<style>
	@import './settings.css';

	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
	}

	.row.stack {
		display: grid;
		gap: 6px;
		max-width: 420px;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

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

	.code {
		margin: 4px 0 0;
		font-size: 32px;
		letter-spacing: 0.2em;
		color: var(--onsa-role-active);
	}

	.code-field {
		letter-spacing: 0.2em;
	}

	progress {
		width: 100%;
		accent-color: var(--onsa-role-position);
	}

	.message {
		margin: 0 0 8px;
		font-size: 13px;
		color: var(--onsa-text-primary);
	}

	.message.muted {
		color: var(--onsa-text-secondary);
	}

	.link {
		border: 0;
		background: none;
		padding: 0;
		font: inherit;
		font-size: 13px;
		color: var(--onsa-text-secondary);
		cursor: pointer;
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.link:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.caution-text {
		color: var(--onsa-role-caution);
	}

	.btn.caution {
		border-color: var(--onsa-role-caution);
		color: var(--onsa-role-caution);
	}

	/* Dark modules on a light ground with a quiet zone, whatever the theme:
	   the theme's ink and paper, swapped on a dark theme so the light one is
	   always the ground. */
	.qr {
		display: block;
		width: min(240px, 100%);
		height: auto;
		margin: 8px 0;
	}

	.qr-ground {
		fill: var(--onsa-surface-app);
	}

	.qr-ink {
		fill: var(--onsa-text-primary);
	}

	:global([data-onsa-base='dark']) .qr-ground {
		fill: var(--onsa-text-primary);
	}

	:global([data-onsa-base='dark']) .qr-ink {
		fill: var(--onsa-surface-app);
	}
</style>
