<script lang="ts">
	import { onMount } from 'svelte';
	import SessionTable from '$lib/components/sessions/SessionTable.svelte';
	import SessionCard from '$lib/components/sessions/SessionCard.svelte';
	import FilterChips from '$lib/components/sessions/FilterChips.svelte';
	import CommandPalette from '$lib/components/search/CommandPalette.svelte';
	import { Icon, iconPaths } from '$lib/components/icons';
	import { sessionsStore } from '$lib/stores/sessions';
	import { generateProjectColorMap } from '$lib/utils/colors';
	import type { SessionSummary } from '$lib/types/backend';

	// Load sessions from store
	let allSessions = $state<SessionSummary[]>([]);
	let loading = $state(false);
	let error = $state<string | null>(null);

	// Subscribe to sessions store
	$effect(() => {
		const unsubscribe = sessionsStore.subscribe(state => {
			allSessions = state.sessions;
			loading = state.loading;
			error = state.error;
		});
		return unsubscribe;
	});

	// Load sessions on mount
	onMount(() => {
		sessionsStore.loadSessions();
	});

	// Generate project colors
	let projectColors = $derived(generateProjectColorMap(allSessions));

	// View state
	let viewMode = $state<'list' | 'card'>('list');
	let searchQuery = $state('');
	let selectedProject = $state<string | null>(null);
	let selectedBranch = $state<string | null>(null);
	let selectedDateRange = $state<string | null>(null);
	let selectedDuration = $state<string | null>(null);

	// Sorting state
	type SortColumn = 'project' | 'duration' | 'messages' | 'date';
	type SortDirection = 'asc' | 'desc';
	let sortColumn = $state<SortColumn>('date');
	let sortDirection = $state<SortDirection>('desc');

	// Pagination
	const pageSize = 50;
	let currentPage = $state(1);

	// Sort and filter sessions
	let sortedAndFilteredSessions = $derived.by(() => {
		let result = [...allSessions];

		// Search filter
		if (searchQuery.trim()) {
			const query = searchQuery.toLowerCase();
			result = result.filter(s =>
				s.project_name.toLowerCase().includes(query) ||
				s.git_branch?.toLowerCase().includes(query)
			);
		}

		// Project filter
		if (selectedProject) {
			result = result.filter(s => s.project_name === selectedProject);
		}

		// Branch filter
		if (selectedBranch) {
			result = result.filter(s => s.git_branch === selectedBranch);
		}

		// Date range filter
		if (selectedDateRange) {
			const now = Date.now();
			const dayMs = 24 * 60 * 60 * 1000;
			let threshold = 0;

			switch (selectedDateRange) {
				case 'today':
					threshold = now - dayMs;
					break;
				case 'week':
					threshold = now - 7 * dayMs;
					break;
				case 'month':
					threshold = now - 30 * dayMs;
					break;
				case 'quarter':
					threshold = now - 90 * dayMs;
					break;
			}

			if (threshold > 0) {
				result = result.filter(s => s.started_at >= threshold);
			}
		}

		// Duration filter
		if (selectedDuration) {
			const hourMs = 60 * 60 * 1000;
			switch (selectedDuration) {
				case 'short':
					result = result.filter(s => (s.duration_ms ?? 0) < 30 * 60 * 1000);
					break;
				case 'medium':
					result = result.filter(s => {
						const d = s.duration_ms ?? 0;
						return d >= 30 * 60 * 1000 && d < hourMs;
					});
					break;
				case 'long':
					result = result.filter(s => {
						const d = s.duration_ms ?? 0;
						return d >= hourMs && d < 2 * hourMs;
					});
					break;
				case 'very-long':
					result = result.filter(s => (s.duration_ms ?? 0) >= 2 * hourMs);
					break;
			}
		}

		// Sort
		result.sort((a, b) => {
			let compare = 0;

			switch (sortColumn) {
				case 'project':
					compare = a.project_name.localeCompare(b.project_name);
					break;
				case 'duration':
					compare = (a.duration_ms ?? 0) - (b.duration_ms ?? 0);
					break;
				case 'messages':
					compare = a.message_count - b.message_count;
					break;
				case 'date':
					compare = a.started_at - b.started_at;
					break;
			}

			return sortDirection === 'asc' ? compare : -compare;
		});

		return result;
	});

	// Paginated sessions
	let paginatedSessions = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return sortedAndFilteredSessions.slice(start, start + pageSize);
	});

	// Total pages
	let totalPages = $derived(Math.ceil(sortedAndFilteredSessions.length / pageSize));

	// Get unique values for filters
	let projects = $derived(
		Array.from(new Set(allSessions.map(s => s.project_name))).sort()
	);

	let branches = $derived(
		Array.from(new Set(allSessions.map(s => s.git_branch).filter((b): b is string => !!b))).sort()
	);

	// Toggle view mode
	function toggleView() {
		viewMode = viewMode === 'list' ? 'card' : 'list';
	}

	// Toggle sort
	function toggleSort(column: SortColumn) {
		if (sortColumn === column) {
			// Toggle direction
			sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
		} else {
			// New column, default to desc
			sortColumn = column;
			sortDirection = 'desc';
		}
	}

	// Go to page
	function goToPage(page: number) {
		if (page >= 1 && page <= totalPages) {
			currentPage = page;
		}
	}

	// Clear individual filters
	function clearProject() {
		selectedProject = null;
	}

	function clearBranch() {
		selectedBranch = null;
	}

	function clearDateRange() {
		selectedDateRange = null;
	}

	function clearDuration() {
		selectedDuration = null;
	}

	function clearAllFilters() {
		selectedProject = null;
		selectedBranch = null;
		selectedDateRange = null;
		selectedDuration = null;
	}

	// Reset page when filters change
	$effect(() => {
		selectedProject;
		selectedBranch;
		selectedDateRange;
		selectedDuration;
		searchQuery;
		currentPage = 1;
	});
</script>

<svelte:head>
	<title>Sessions - Claude Session Manager</title>
</svelte:head>

<!-- Command Palette (Global) -->
<CommandPalette sessions={allSessions} />

<div class="space-y-6">
	<!-- Loading State -->
	{#if loading}
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<div class="inline-block h-8 w-8 animate-spin rounded-full border-4 border-solid border-primary border-r-transparent"></div>
				<p class="mt-4 text-sm text-muted-foreground">Loading sessions...</p>
			</div>
		</div>
	{:else if error}
		<!-- Error State -->
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<Icon size={48}>
					{#snippet children()}
						<path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z" />
					{/snippet}
				</Icon>
				<h3 class="mt-4 text-lg font-medium">Failed to load sessions</h3>
				<p class="mt-2 text-sm text-muted-foreground">{error}</p>
				<button
					onclick={() => sessionsStore.retry()}
					class="mt-4 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90"
				>
					Retry
				</button>
			</div>
		</div>
	{:else}
		<!-- Header -->
		<div class="flex items-center justify-between">
			<h1 class="text-2xl font-bold">
				Sessions ({sortedAndFilteredSessions.length})
			</h1>
		<div class="flex items-center gap-2">
			<!-- Search -->
			<div class="relative">
				<input
					type="text"
					placeholder="Search sessions... (⌘K)"
					bind:value={searchQuery}
					class="h-9 w-64 rounded-md border border-border bg-background px-3 pr-16 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
				/>
				<div class="absolute right-2 top-1/2 flex -translate-y-1/2 items-center gap-1 text-muted-foreground">
					<Icon size={16}>
						{#snippet children()}
							<path d={iconPaths.search} />
						{/snippet}
					</Icon>
					<kbd class="rounded border border-border px-1 text-[10px]">⌘K</kbd>
				</div>
			</div>

			<!-- View Toggle -->
			<button
				onclick={toggleView}
				class="flex h-9 items-center gap-2 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent"
				title={viewMode === 'list' ? 'Switch to Card View' : 'Switch to List View'}
			>
				<Icon size={16}>
					{#snippet children()}
						{#if viewMode === 'list'}
							<path d="M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z" />
						{:else}
							<path d="M3 12h18M3 6h18M3 18h18" />
						{/if}
					{/snippet}
				</Icon>
				<span>{viewMode === 'list' ? 'Card' : 'List'}</span>
			</button>
		</div>
	</div>

	<!-- Active Filter Chips -->
	<FilterChips
		{selectedProject}
		{selectedBranch}
		{selectedDateRange}
		{selectedDuration}
		onClearProject={clearProject}
		onClearBranch={clearBranch}
		onClearDateRange={clearDateRange}
		onClearDuration={clearDuration}
		onClearAll={clearAllFilters}
	/>

	<!-- Filters -->
	<div class="flex flex-wrap items-center gap-3">
		<!-- Project Filter -->
		<select
			bind:value={selectedProject}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			<option value={null}>All Projects</option>
			{#each projects as project}
				<option value={project}>{project}</option>
			{/each}
		</select>

		<!-- Branch Filter -->
		<select
			bind:value={selectedBranch}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			<option value={null}>All Branches</option>
			{#each branches as branch}
				<option value={branch}>{branch}</option>
			{/each}
		</select>

		<!-- Date Range Filter -->
		<select
			bind:value={selectedDateRange}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			<option value={null}>All Time</option>
			<option value="today">Today</option>
			<option value="week">Last 7 Days</option>
			<option value="month">Last 30 Days</option>
			<option value="quarter">Last 90 Days</option>
		</select>

		<!-- Duration Filter -->
		<select
			bind:value={selectedDuration}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			<option value={null}>Any Duration</option>
			<option value="short">&lt; 30 min</option>
			<option value="medium">30 min - 1 hour</option>
			<option value="long">1 - 2 hours</option>
			<option value="very-long">&gt; 2 hours</option>
		</select>
	</div>

	<!-- Session List/Grid -->
	{#if sortedAndFilteredSessions.length === 0}
		<div class="flex h-64 items-center justify-center rounded-lg border border-border bg-card">
			<div class="text-center">
				<Icon size={48}>
					{#snippet children()}
						<path d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
					{/snippet}
				</Icon>
				<h3 class="mt-4 text-lg font-medium">No sessions found</h3>
				<p class="mt-2 text-sm text-muted-foreground">
					{#if searchQuery || selectedProject || selectedBranch || selectedDateRange || selectedDuration}
						Try adjusting your filters
					{:else}
						Start a new Claude Code session to see it here
					{/if}
				</p>
			</div>
		</div>
	{:else if viewMode === 'list'}
		<SessionTable sessions={paginatedSessions} sortColumn={sortColumn} sortDirection={sortDirection} onSort={toggleSort} {projectColors} />
	{:else}
		<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
			{#each paginatedSessions as session}
				<SessionCard {session} projectColor={projectColors.get(session.project_name)} />
			{/each}
		</div>
	{/if}

	<!-- Pagination -->
	{#if totalPages > 1}
		<div class="flex items-center justify-center gap-2">
			<button
				onclick={() => goToPage(currentPage - 1)}
				disabled={currentPage === 1}
				class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50 hover:bg-accent"
			>
				←
			</button>

			{#each Array.from({ length: Math.min(5, totalPages) }, (_, i) => i + 1) as page}
				<button
					onclick={() => goToPage(page)}
					class="rounded-md px-3 py-1 text-sm"
					class:bg-primary={page === currentPage}
					class:text-primary-foreground={page === currentPage}
					class:border={page !== currentPage}
					class:border-border={page !== currentPage}
					class:hover:bg-accent={page !== currentPage}
				>
					{page}
				</button>
			{/each}

			{#if totalPages > 5}
				<span class="text-sm text-muted-foreground">...</span>
				<button
					onclick={() => goToPage(totalPages)}
					class="rounded-md border border-border px-3 py-1 text-sm hover:bg-accent"
				>
					{totalPages}
				</button>
			{/if}

			<button
				onclick={() => goToPage(currentPage + 1)}
				disabled={currentPage === totalPages}
				class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50 hover:bg-accent"
			>
				→
			</button>
		</div>
	{/if}
	{/if}
</div>
