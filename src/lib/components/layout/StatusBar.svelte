<script lang="ts">
	import { onMount } from 'svelte';
	import { Icon, iconPaths } from '$lib/components/icons';
	import { getIndexStatus } from '$lib/api/indexing';
	import type { IndexStatus } from '$lib/types/api';

	const isTauri = typeof window !== 'undefined' && 'isTauri' in window && !!window.isTauri;

	let indexStatus = $state<IndexStatus>({
		is_indexing: false,
		last_indexed_at: null,
		total_sessions: 0,
		index_size_bytes: 0
	});
	let error = $state<string | null>(null);

	// Format timestamp to relative time
	function formatRelativeTime(timestamp: number | null): string {
		if (!timestamp) return 'Never';

		const now = Date.now();
		const diff = now - timestamp;
		const minutes = Math.floor(diff / 60000);

		if (minutes < 1) return 'Just now';
		if (minutes < 60) return `${minutes} min ago`;

		const hours = Math.floor(minutes / 60);
		if (hours < 24) return `${hours} hr ago`;

		const days = Math.floor(hours / 24);
		return `${days} day${days > 1 ? 's' : ''} ago`;
	}

	// Load index status
	async function loadStatus() {
		try {
			indexStatus = await getIndexStatus();
			error = null;
		} catch (e) {
			console.error('Failed to load index status:', e);
			error = e instanceof Error ? e.message : String(e);

			// Fallback to mock data if API fails
			if (!isTauri) {
				indexStatus = {
					is_indexing: false,
					last_indexed_at: Date.now() - 120000, // 2 min ago
					total_sessions: 234,
					index_size_bytes: 1024 * 1024 * 15
				};
				error = null;
			}
		}
	}

	onMount(() => {
		loadStatus();

		// Poll every 10 seconds
		const interval = setInterval(loadStatus, 10000);
		return () => clearInterval(interval);
	});
</script>

<div class="flex h-7 items-center justify-between border-t border-border bg-card px-4 text-xs">
	<!-- Left: Search hint -->
	<div class="flex items-center gap-2 text-muted-foreground">
		<Icon size={14}>
			{#snippet children()}
				<path d={iconPaths.search} />
			{/snippet}
		</Icon>
		<span>
			<kbd class="rounded bg-accent px-1.5 py-0.5 font-mono text-xs">⌘K</kbd>
			Search anywhere...
		</span>
	</div>

	<!-- Right: Index status -->
	<div class="flex items-center gap-3">
		<div class="flex items-center gap-1.5">
			{#if error}
				<div class="h-2 w-2 rounded-full bg-destructive" title={error}></div>
				<span class="text-destructive">Index error</span>
			{:else if indexStatus.is_indexing}
				<div class="h-2 w-2 animate-pulse rounded-full bg-prism-blue" title="Indexing..."></div>
				<span class="text-muted-foreground">Indexing...</span>
			{:else}
				<div class="h-2 w-2 rounded-full bg-prism-emerald" title="Index up to date"></div>
				<span class="text-muted-foreground">
					{indexStatus.total_sessions} sessions • {formatRelativeTime(indexStatus.last_indexed_at)}
				</span>
			{/if}
		</div>
	</div>
</div>
