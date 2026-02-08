<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import { Icon } from '$lib/components/icons';
	import { formatTime, formatDuration } from '$lib/utils/format';
	import { isTauri } from '$lib/utils/tauri';
	import { getUserFriendlyError } from '$lib/utils/errors';

	const isInTauri = isTauri();

	// Watcher state
	let watcherActive = $state(false);
	let watcherError = $state<string | null>(null);
	let startingWatcher = $state(false);

	// File events
	interface FileEvent {
		session_id: string;
		change_type: 'created' | 'modified' | 'deleted';
		timestamp: number;
	}
	let fileEvents = $state<FileEvent[]>([]);
	let unlistenFn: UnlistenFn | null = null;

	// Index status
	interface IndexStatus {
		total_sessions: number;
		last_indexed_at: number | null;
		is_indexing: boolean;
	}
	let indexStatus = $state<IndexStatus>({
		total_sessions: 0,
		last_indexed_at: null,
		is_indexing: false
	});

	// Active sessions (sessions modified in last 5 minutes)
	interface ActiveSession {
		id: string;
		project_name: string;
		last_modified: number;
		duration_ms: number;
	}
	let activeSessions = $state<ActiveSession[]>([]);

	onMount(() => {
		// Initialize data
		(async () => {
			await loadIndexStatus();
			await loadActiveSessions();

			if (isInTauri) {
				// Listen for file events
				unlistenFn = await listen<FileEvent>('session-file-changed', (event) => {
					const newEvent = event.payload;
					fileEvents = [newEvent, ...fileEvents].slice(0, 50); // Keep last 50 events

					// Update active sessions on file change
					loadActiveSessions();
				});
			}
		})();

		// Refresh status and active sessions periodically
		const statusInterval = setInterval(() => {
			loadIndexStatus();
		}, 10000); // Every 10 seconds

		const sessionsInterval = setInterval(() => {
			loadActiveSessions();
		}, 30000); // Every 30 seconds

		return () => {
			clearInterval(statusInterval);
			clearInterval(sessionsInterval);
		};
	});

	onDestroy(() => {
		if (unlistenFn) {
			unlistenFn();
		}
	});

	async function loadIndexStatus() {
		if (!isInTauri) {
			// Mock data for dev
			indexStatus = {
				total_sessions: 234,
				last_indexed_at: Date.now() - 300000,
				is_indexing: false
			};
			return;
		}

		try {
			const status = await invoke<IndexStatus>('get_index_status');
			indexStatus = status;
		} catch (err) {
			console.error('Failed to load index status:', err);
		}
	}

	async function loadActiveSessions() {
		if (!isInTauri) {
			// Mock data for dev
			activeSessions = [
				{
					id: 'abc123',
					project_name: 'prism',
					last_modified: Date.now() - 60000,
					duration_ms: 1800000
				},
				{
					id: 'def456',
					project_name: 'test-project',
					last_modified: Date.now() - 120000,
					duration_ms: 900000
				}
			];
			return;
		}

		try {
			// Get recent sessions (modified in last 5 minutes)
			const fiveMinutesAgo = Date.now() - 5 * 60 * 1000;
			const result = await invoke<{ sessions: any[] }>('get_sessions', {
				query: {
					cursor: null,
					limit: 10,
					project_filter: null,
					date_range: [fiveMinutesAgo, Date.now()],
					git_branch_filter: null
				}
			});

			activeSessions = result.sessions.map((s) => ({
				id: s.id,
				project_name: s.project_name,
				last_modified: s.started_at,
				duration_ms: s.duration_ms || 0
			}));
		} catch (err) {
			console.error('Failed to load active sessions:', err);
			activeSessions = [];
		}
	}

	async function startWatcher() {
		if (!isInTauri) return;

		startingWatcher = true;
		watcherError = null;

		try {
			await invoke('start_watcher');
			watcherActive = true;
		} catch (err) {
			watcherError = getUserFriendlyError(err);
			console.error('Failed to start watcher:', err);
		} finally {
			startingWatcher = false;
		}
	}

	async function stopWatcher() {
		if (!isInTauri) return;

		try {
			await invoke('stop_watcher');
			watcherActive = false;
		} catch (err) {
			watcherError = getUserFriendlyError(err);
			console.error('Failed to stop watcher:', err);
		}
	}

	function getEventIcon(changeType: string): string {
		switch (changeType) {
			case 'created':
				return 'M12 4v16m8-8H4';
			case 'modified':
				return 'M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z';
			case 'deleted':
				return 'M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16';
			default:
				return 'M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z';
		}
	}

	function getEventColor(changeType: string): string {
		switch (changeType) {
			case 'created':
				return 'text-prism-emerald';
			case 'modified':
				return 'text-prism-blue';
			case 'deleted':
				return 'text-destructive';
			default:
				return 'text-muted-foreground';
		}
	}
</script>

<svelte:head>
	<title>Monitor - Prism</title>
</svelte:head>

<div class="space-y-6">
	<!-- Header -->
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold">Real-time Monitor</h1>
			<p class="mt-1 text-sm text-muted-foreground">
				Monitor active sessions and file changes in real-time
			</p>
		</div>

		<!-- Watcher Control -->
		<button
			onclick={watcherActive ? stopWatcher : startWatcher}
			disabled={startingWatcher}
			class="flex h-9 items-center gap-2 rounded-md border px-4 text-sm font-medium transition-colors {watcherActive
				? 'border-prism-emerald/20 bg-prism-emerald/10 text-prism-emerald hover:bg-prism-emerald/20'
				: 'border-border bg-background hover:bg-accent'} disabled:opacity-50 disabled:cursor-not-allowed"
		>
			{#if startingWatcher}
				<div class="h-2 w-2 animate-spin rounded-full border border-current border-r-transparent"></div>
			{:else}
				<div class="h-2 w-2 rounded-full {watcherActive ? 'bg-prism-emerald animate-pulse' : 'bg-muted'}"></div>
			{/if}
			<span>
				{#if startingWatcher}
					Starting...
				{:else if watcherActive}
					Watcher Active
				{:else}
					Start Watcher
				{/if}
			</span>
		</button>
	</div>

	<!-- Error Message -->
	{#if watcherError}
		<div class="rounded-lg border border-red-500/20 bg-red-500/10 p-4">
			<div class="flex items-center gap-2">
				<Icon size={20}>
					{#snippet children()}
						<path
							d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z"
						/>
					{/snippet}
				</Icon>
				<span class="text-sm text-red-500">{watcherError}</span>
			</div>
		</div>
	{/if}

	<!-- Status Cards -->
	<div class="grid grid-cols-1 gap-4 md:grid-cols-3">
		<!-- Index Status -->
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="flex items-center justify-between">
				<h3 class="text-sm font-medium text-muted-foreground">Total Sessions</h3>
				<Icon size={16}>
					{#snippet children()}
						<path
							d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4m0 5c0 2.21-3.582 4-8 4s-8-1.79-8-4"
						/>
					{/snippet}
				</Icon>
			</div>
			<div class="mt-2">
				<div class="text-2xl font-bold">{indexStatus.total_sessions}</div>
				<div class="mt-1 flex items-center gap-1 text-xs">
					{#if indexStatus.is_indexing}
						<div class="h-2 w-2 animate-pulse rounded-full bg-prism-peach"></div>
						<span class="text-prism-peach">Indexing...</span>
					{:else if indexStatus.last_indexed_at}
						<div class="h-2 w-2 rounded-full bg-prism-emerald"></div>
						<span class="text-muted-foreground">
							Updated {formatTime(indexStatus.last_indexed_at)}
						</span>
					{:else}
						<div class="h-2 w-2 rounded-full bg-gray-500"></div>
						<span class="text-muted-foreground">Not indexed</span>
					{/if}
				</div>
			</div>
		</div>

		<!-- Active Sessions -->
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="flex items-center justify-between">
				<h3 class="text-sm font-medium text-muted-foreground">Active Sessions</h3>
				<Icon size={16}>
					{#snippet children()}
						<path
							d="M13 10V3L4 14h7v7l9-11h-7z"
						/>
					{/snippet}
				</Icon>
			</div>
			<div class="mt-2">
				<div class="text-2xl font-bold">
					{activeSessions.length}
				</div>
				<div class="mt-1 text-xs text-muted-foreground">
					Last 5 minutes
				</div>
			</div>
		</div>

		<!-- File Events -->
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="flex items-center justify-between">
				<h3 class="text-sm font-medium text-muted-foreground">File Events</h3>
				<Icon size={16}>
					{#snippet children()}
						<path
							d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
						/>
					{/snippet}
				</Icon>
			</div>
			<div class="mt-2">
				<div class="text-2xl font-bold">{fileEvents.length}</div>
				<div class="mt-1 flex items-center gap-1 text-xs text-muted-foreground">
					{#if watcherActive}
						<div class="h-2 w-2 animate-pulse rounded-full bg-prism-emerald"></div>
						<span>Monitoring...</span>
					{:else}
						<div class="h-2 w-2 rounded-full bg-gray-500"></div>
						<span>Watcher stopped</span>
					{/if}
				</div>
			</div>
		</div>
	</div>

	<!-- Active Sessions List -->
	<div class="rounded-lg border border-border bg-card">
		<div class="border-b border-border px-4 py-3">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">Active Sessions</h2>
				{#if activeSessions.length > 0}
					<span class="text-sm text-muted-foreground">
						{activeSessions.length} active
					</span>
				{/if}
			</div>
		</div>
		{#if activeSessions.length === 0}
			<div class="flex h-32 items-center justify-center text-muted-foreground">
				<div class="text-center">
					<Icon size={32}>
						{#snippet children()}
							<path d="M13 10V3L4 14h7v7l9-11h-7z" />
						{/snippet}
					</Icon>
					<p class="mt-2 text-sm">No active sessions in last 5 minutes</p>
				</div>
			</div>
		{:else}
			<div class="divide-y divide-border">
				{#each activeSessions as session}
					<a
						href="/sessions/{session.id}"
						class="block px-4 py-3 transition-colors hover:bg-accent"
					>
						<div class="flex items-center justify-between">
							<div class="min-w-0 flex-1">
								<div class="font-medium">{session.project_name}</div>
								<div class="text-sm text-muted-foreground">
									{session.id.slice(0, 12)}...
								</div>
							</div>
							<div class="text-right">
								<div class="text-sm font-medium">
									{formatDuration(session.duration_ms)}
								</div>
								<div class="text-xs text-muted-foreground">
									{formatTime(session.last_modified)}
								</div>
							</div>
						</div>
					</a>
				{/each}
			</div>
		{/if}
	</div>

	<!-- File Events Feed -->
	<div class="rounded-lg border border-border bg-card">
		<div class="border-b border-border px-4 py-3">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">Live Event Feed</h2>
				{#if fileEvents.length > 0}
					<button
						onclick={() => (fileEvents = [])}
						class="text-sm text-muted-foreground hover:text-foreground"
					>
						Clear
					</button>
				{/if}
			</div>
		</div>
		<div class="max-h-96 overflow-y-auto">
			{#if fileEvents.length === 0}
				<div class="flex h-32 items-center justify-center text-muted-foreground">
					<p>
						{watcherActive ? 'Waiting for file changes...' : 'Start watcher to see events'}
					</p>
				</div>
			{:else}
				<div class="divide-y divide-border">
					{#each fileEvents as event}
						<div class="px-4 py-2">
							<div class="flex items-center gap-3">
								<Icon size={16} class={getEventColor(event.change_type)}>
									{#snippet children()}
										<path d={getEventIcon(event.change_type)} />
									{/snippet}
								</Icon>
								<div class="min-w-0 flex-1">
									<div class="flex items-center gap-2">
										<span class="text-sm font-medium capitalize {getEventColor(event.change_type)}">
											{event.change_type}
										</span>
										<span class="text-xs text-muted-foreground">
											{formatTime(event.timestamp)}
										</span>
									</div>
									<div class="text-xs text-muted-foreground">
										{event.session_id}
									</div>
								</div>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</div>
	</div>
</div>
