<script lang="ts">
	/**
	 * Command Palette - Global search with Cmd+K
	 * Provides quick navigation to sessions and pages with keyboard shortcuts
	 */
	import { Icon, iconPaths } from '$lib/components/icons';
	import type { SessionSummary } from '$lib/types/backend';
	import { goto } from '$app/navigation';

	interface CommandPaletteProps {
		sessions: SessionSummary[];
		onClose?: () => void;
	}

	interface Page {
		name: string;
		path: string;
		icon: string;
		description: string;
	}

	let { sessions, onClose }: CommandPaletteProps = $props();

	// Pages for navigation
	const pages: Page[] = [
		{ name: 'Dashboard', path: '/', icon: 'M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6', description: 'Session overview and analytics' },
		{ name: 'Sessions', path: '/sessions', icon: 'M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z', description: 'Browse all sessions' },
		{ name: 'Tasks', path: '/tasks', icon: 'M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2', description: 'Task management' },
		{ name: 'Plans', path: '/plans', icon: 'M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z', description: 'Implementation plans' },
		{ name: 'Analytics', path: '/analytics', icon: 'M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z', description: 'Usage statistics' },
		{ name: 'Monitor', path: '/monitor', icon: 'M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z', description: 'Real-time monitoring' },
		{ name: 'Search', path: '/search', icon: 'M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z', description: 'Full-text search' },
		{ name: 'Insights', path: '/insights', icon: 'M9.663 17h4.673M12 3v1m6.364 1.636l-.707.707M21 12h-1M4 12H3m3.343-5.657l-.707-.707m2.828 9.9a5 5 0 117.072 0l-.548.547A3.374 3.374 0 0014 18.469V19a2 2 0 11-4 0v-.531c0-.895-.356-1.754-.988-2.386l-.548-.547z', description: 'Knowledge insights' }
	];

	// State
	let isOpen = $state(false);
	let searchQuery = $state('');
	let selectedIndex = $state(0);
	let activeTab = $state<'sessions' | 'pages'>('sessions');

	// Filtered sessions
	const filteredSessions = $derived.by(() => {
		if (!searchQuery.trim()) return sessions.slice(0, 5);

		const query = searchQuery.toLowerCase();
		return sessions
			.filter(
				(s) =>
					s.project_name.toLowerCase().includes(query) ||
					s.git_branch?.toLowerCase().includes(query)
			)
			.slice(0, 10);
	});

	// Filtered pages
	const filteredPages = $derived.by(() => {
		if (!searchQuery.trim()) return pages;

		const query = searchQuery.toLowerCase();
		return pages.filter(
			(p) =>
				p.name.toLowerCase().includes(query) ||
				p.description.toLowerCase().includes(query)
		);
	});

	// Current results based on active tab
	const currentResults = $derived(activeTab === 'sessions' ? filteredSessions : filteredPages);
	const resultCount = $derived(currentResults.length);

	// Reset selection when results change
	$effect(() => {
		currentResults;
		selectedIndex = 0;
	});

	// Global keyboard listener
	$effect(() => {
		const handleKeyDown = (e: KeyboardEvent) => {
			// Cmd+K / Ctrl+K to open
			if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
				e.preventDefault();
				isOpen = true;
				return;
			}

			// ESC to close
			if (e.key === 'Escape' && isOpen) {
				isOpen = false;
				searchQuery = '';
				activeTab = 'sessions';
				return;
			}

			// Tab to switch between tabs
			if (isOpen && e.key === 'Tab') {
				e.preventDefault();
				activeTab = activeTab === 'sessions' ? 'pages' : 'sessions';
				return;
			}

			// Arrow navigation
			if (isOpen && resultCount > 0) {
				if (e.key === 'ArrowDown') {
					e.preventDefault();
					selectedIndex = (selectedIndex + 1) % resultCount;
				} else if (e.key === 'ArrowUp') {
					e.preventDefault();
					selectedIndex = (selectedIndex - 1 + resultCount) % resultCount;
				} else if (e.key === 'Enter') {
					e.preventDefault();
					const selected = currentResults[selectedIndex];
					if (selected) {
						if (activeTab === 'sessions') {
							goto(`/sessions/${(selected as SessionSummary).id}`);
						} else {
							goto((selected as Page).path);
						}
						isOpen = false;
						searchQuery = '';
						activeTab = 'sessions';
					}
				}
			}
		};

		window.addEventListener('keydown', handleKeyDown);
		return () => window.removeEventListener('keydown', handleKeyDown);
	});

	// Format duration
	function formatDuration(ms: number | null): string {
		if (!ms) return '0m';
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	// Format date
	function formatDate(timestamp: number): string {
		const date = new Date(timestamp);
		const now = new Date();
		const diff = now.getTime() - date.getTime();
		const days = Math.floor(diff / (24 * 60 * 60 * 1000));

		if (days === 0) return 'Today';
		if (days === 1) return 'Yesterday';
		if (days < 7) return `${days}d ago`;
		return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
	}

	// Handle backdrop click
	function handleBackdropClick() {
		isOpen = false;
		searchQuery = '';
		activeTab = 'sessions';
		onClose?.();
	}

	// Navigate to page
	function navigateToPage(path: string) {
		goto(path);
		isOpen = false;
		searchQuery = '';
		activeTab = 'sessions';
	}

	// Navigate to session
	function navigateToSession(id: string) {
		goto(`/sessions/${id}`);
		isOpen = false;
		searchQuery = '';
		activeTab = 'sessions';
	}
</script>

{#if isOpen}
	<!-- Backdrop -->
	<div
		class="fixed inset-0 z-50 bg-black/50 backdrop-blur-sm"
		onclick={handleBackdropClick}
		role="button"
		tabindex="-1"
	></div>

	<!-- Command Palette Modal -->
	<div class="fixed inset-0 z-50 flex items-start justify-center pt-[20vh]">
		<div
			class="w-full max-w-2xl rounded-lg border border-border bg-background shadow-2xl"
			onclick={(e) => e.stopPropagation()}
			role="dialog"
			aria-modal="true"
		>
			<!-- Search Input -->
			<div class="flex items-center gap-3 border-b border-border p-4">
				<Icon size={20}>
					{#snippet children()}
						<path d={iconPaths.search} />
					{/snippet}
				</Icon>
				<input
					type="text"
					placeholder={activeTab === 'sessions' ? 'Search sessions...' : 'Search pages...'}
					bind:value={searchQuery}
					class="flex-1 bg-transparent text-lg outline-none placeholder:text-muted-foreground"
					autofocus
				/>
				<kbd class="rounded border border-border px-2 py-1 text-xs text-muted-foreground">
					ESC
				</kbd>
			</div>

			<!-- Tabs -->
			<div class="flex border-b border-border">
				<button
					onclick={() => (activeTab = 'sessions')}
					class="flex-1 border-b-2 px-4 py-2 text-sm font-medium transition-colors"
					class:border-primary={activeTab === 'sessions'}
					class:text-foreground={activeTab === 'sessions'}
					class:border-transparent={activeTab !== 'sessions'}
					class:text-muted-foreground={activeTab !== 'sessions'}
				>
					Sessions ({filteredSessions.length})
				</button>
				<button
					onclick={() => (activeTab = 'pages')}
					class="flex-1 border-b-2 px-4 py-2 text-sm font-medium transition-colors"
					class:border-primary={activeTab === 'pages'}
					class:text-foreground={activeTab === 'pages'}
					class:border-transparent={activeTab !== 'pages'}
					class:text-muted-foreground={activeTab !== 'pages'}
				>
					Pages ({filteredPages.length})
				</button>
			</div>

			<!-- Results -->
			<div class="max-h-[400px] overflow-y-auto p-2">
				{#if activeTab === 'sessions'}
					{#if filteredSessions.length === 0}
						<div class="flex h-32 items-center justify-center text-sm text-muted-foreground">
							No sessions found
						</div>
					{:else}
						{#each filteredSessions as session, i}
							<button
								onclick={() => navigateToSession(session.id)}
								class="flex w-full items-center gap-3 rounded-md p-3 text-left transition-colors hover:bg-accent"
								class:bg-accent={i === selectedIndex}
							>
								<!-- Status Dot -->
								<div
									class="h-2 w-2 rounded-full"
									class:bg-prism-emerald={!session.ended_at}
									class:bg-muted-foreground={session.ended_at}
								></div>

								<!-- Content -->
								<div class="min-w-0 flex-1">
									<div class="flex items-center gap-2">
										<span class="truncate font-medium">{session.project_name}</span>
										{#if session.git_branch}
											<span
												class="truncate rounded bg-primary/10 px-2 py-0.5 text-xs text-primary"
											>
												{session.git_branch}
											</span>
										{/if}
									</div>
									<div class="mt-1 flex items-center gap-3 text-xs text-muted-foreground">
										<span>{formatDuration(session.duration_ms)}</span>
										<span>{session.message_count} msgs</span>
										<span>{formatDate(session.started_at)}</span>
									</div>
								</div>

								<!-- Arrow Hint -->
								{#if i === selectedIndex}
									<div class="text-muted-foreground">
										<Icon size={16}>
											{#snippet children()}
												<path d="M5 12h14M12 5l7 7-7 7" />
											{/snippet}
										</Icon>
									</div>
								{/if}
							</button>
						{/each}
					{/if}
				{:else}
					{#if filteredPages.length === 0}
						<div class="flex h-32 items-center justify-center text-sm text-muted-foreground">
							No pages found
						</div>
					{:else}
						{#each filteredPages as page, i}
							<button
								onclick={() => navigateToPage(page.path)}
								class="flex w-full items-center gap-3 rounded-md p-3 text-left transition-colors hover:bg-accent"
								class:bg-accent={i === selectedIndex}
							>
								<!-- Icon -->
								<Icon size={20}>
									{#snippet children()}
										<path d={page.icon} />
									{/snippet}
								</Icon>

								<!-- Content -->
								<div class="min-w-0 flex-1">
									<div class="font-medium">{page.name}</div>
									<div class="mt-1 text-xs text-muted-foreground">{page.description}</div>
								</div>

								<!-- Arrow Hint -->
								{#if i === selectedIndex}
									<div class="text-muted-foreground">
										<Icon size={16}>
											{#snippet children()}
												<path d="M5 12h14M12 5l7 7-7 7" />
											{/snippet}
										</Icon>
									</div>
								{/if}
							</button>
						{/each}
					{/if}
				{/if}
			</div>

			<!-- Footer -->
			<div class="flex items-center justify-between border-t border-border px-4 py-2 text-xs text-muted-foreground">
				<div class="flex items-center gap-4">
					<span class="flex items-center gap-1">
						<kbd class="rounded border border-border px-1.5 py-0.5">Tab</kbd>
						Switch
					</span>
					<span class="flex items-center gap-1">
						<kbd class="rounded border border-border px-1.5 py-0.5">↑↓</kbd>
						Navigate
					</span>
					<span class="flex items-center gap-1">
						<kbd class="rounded border border-border px-1.5 py-0.5">↵</kbd>
						Select
					</span>
				</div>
				<span>Cmd+K to toggle</span>
			</div>
		</div>
	</div>
{/if}
