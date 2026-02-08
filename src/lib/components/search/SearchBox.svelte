<script lang="ts">
	import { goto } from '$app/navigation';
	import { searchSessions } from '$lib/api/search';
	import type { SearchResult } from '$lib/types/api';

	const isTauri = typeof window !== 'undefined' && 'isTauri' in window && !!window.isTauri;

	let query = $state('');
	let results = $state<SearchResult[]>([]);
	let isSearching = $state(false);
	let showResults = $state(false);
	let searchTimeout: ReturnType<typeof setTimeout> | null = null;

	// Handle input change with debounce
	async function handleInput(e: Event) {
		const input = e.target as HTMLInputElement;
		query = input.value;

		if (searchTimeout) {
			clearTimeout(searchTimeout);
		}

		if (query.trim().length < 2) {
			results = [];
			showResults = false;
			return;
		}

		isSearching = true;
		searchTimeout = setTimeout(async () => {
			await performSearch();
		}, 300); // 300ms debounce
	}

	async function performSearch() {
		if (!query.trim() || !isTauri) {
			isSearching = false;
			return;
		}

		try {
			const searchResults = await searchSessions({
				query: query.trim(),
				limit: 5 // Show top 5 results
			});
			results = searchResults.results;
			showResults = results.length > 0;
		} catch (error) {
			console.error('Search failed:', error);
			results = [];
			showResults = false;
		} finally {
			isSearching = false;
		}
	}

	// Handle result click
	function selectResult(sessionId: string) {
		goto(`/sessions/${sessionId}`);
		query = '';
		results = [];
		showResults = false;
	}

	// Handle keyboard shortcuts
	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			query = '';
			results = [];
			showResults = false;
		} else if (e.key === 'Enter' && results.length > 0) {
			// Select first result on Enter
			selectResult(results[0]!.session_id);
		}
	}

	// Close results when clicking outside
	function handleClickOutside(_e: MouseEvent) {
		if (showResults) {
			showResults = false;
		}
	}

	// Format timestamp
	function formatDate(timestamp: number): string {
		const date = new Date(timestamp);
		const now = new Date();
		const diff = now.getTime() - date.getTime();
		const days = Math.floor(diff / (1000 * 60 * 60 * 24));

		if (days === 0) return 'Today';
		if (days === 1) return 'Yesterday';
		if (days < 7) return `${days} days ago`;
		return date.toLocaleDateString();
	}
</script>

<svelte:document onclick={handleClickOutside} />

<div class="relative" data-tauri-drag-region="false">
	<!-- Search Input -->
	<div class="flex items-center gap-2 rounded-md border border-border bg-secondary px-3 py-1.5">
		<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="text-muted-foreground">
			<circle cx="11" cy="11" r="8" />
			<path d="m21 21-4.35-4.35" />
		</svg>
		<input
			type="text"
			placeholder="Search..."
			bind:value={query}
			oninput={handleInput}
			onkeydown={handleKeydown}
			class="w-40 bg-transparent text-xs text-foreground outline-none placeholder:text-muted-foreground"
			aria-label="Global search"
		/>
		{#if isSearching}
			<div class="h-3 w-3 animate-spin rounded-full border-2 border-primary border-t-transparent"></div>
		{:else}
			<kbd class="rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground">
				/
			</kbd>
		{/if}
	</div>

	<!-- Search Results Dropdown -->
	{#if showResults && results.length > 0}
		<div class="absolute top-full left-0 right-0 mt-1 rounded-md border border-border bg-card shadow-lg z-50 max-w-md">
			<div class="p-2 space-y-1">
				{#each results as result}
					<button
						onclick={() => selectResult(result.session_id)}
						class="w-full text-left px-3 py-2 rounded-md hover:bg-accent transition-colors"
					>
						<div class="text-xs font-medium text-foreground truncate">
							{result.title}
						</div>
						<div class="mt-0.5 text-[10px] text-muted-foreground truncate">
							{result.snippet}
						</div>
						<div class="mt-1 flex items-center gap-2 text-[10px] text-muted-foreground">
							<span>{result.project_name}</span>
							<span>•</span>
							<span>{formatDate(result.timestamp)}</span>
						</div>
					</button>
				{/each}
			</div>
		</div>
	{/if}
</div>
