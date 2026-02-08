<script lang="ts">
	/**
	 * Example component demonstrating Mock API usage
	 * 
	 * This component can be used as a reference for:
	 * - Loading data from API
	 * - Handling loading states
	 * - Error handling
	 * - Type-safe data access
	 */

	import { api, type SessionSummary } from '$lib/api';
	import type { Snippet } from 'svelte';

	type Props = {
		children?: Snippet;
	};

	let { children }: Props = $props();

	// State
	let sessions = $state<SessionSummary[]>([]);
	let loading = $state(true);
	let error = $state<string | null>(null);

	// Load sessions on mount
	$effect(() => {
		loadSessions();
	});

	async function loadSessions() {
		loading = true;
		error = null;

		try {
			const result = await api.sessions.getAll({
				limit: 10,
				sort_by: 'date',
				sort_order: 'desc'
			});

			sessions = result.sessions;
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load sessions';
			console.error('Error loading sessions:', e);
		} finally {
			loading = false;
		}
	}

	function formatDuration(ms: number | null): string {
		if (!ms) return 'Unknown';

		const hours = Math.floor(ms / (1000 * 60 * 60));
		const minutes = Math.floor((ms % (1000 * 60 * 60)) / (1000 * 60));

		if (hours > 0) {
			return `${hours}h ${minutes}m`;
		}
		return `${minutes}m`;
	}

	function formatDate(timestamp: number): string {
		const date = new Date(timestamp);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffHours = Math.floor(diffMs / (1000 * 60 * 60));

		if (diffHours < 1) {
			return 'Just now';
		} else if (diffHours < 24) {
			return `${diffHours}h ago`;
		} else {
			return date.toLocaleDateString();
		}
	}
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<h2 class="text-2xl font-bold">Recent Sessions</h2>
		<button
			onclick={loadSessions}
			class="rounded-md bg-primary px-4 py-2 text-sm text-primary-foreground hover:bg-primary/90"
			disabled={loading}
		>
			{loading ? 'Loading...' : 'Refresh'}
		</button>
	</div>

	{#if error}
		<div class="rounded-md border border-destructive bg-destructive/10 p-4 text-destructive">
			<p class="font-medium">Error loading sessions</p>
			<p class="text-sm">{error}</p>
		</div>
	{:else if loading}
		<div class="flex items-center justify-center p-12">
			<div class="text-muted-foreground">Loading sessions...</div>
		</div>
	{:else if sessions.length === 0}
		<div class="rounded-md border border-border bg-muted/30 p-12 text-center">
			<p class="text-muted-foreground">No sessions found</p>
		</div>
	{:else}
		<div class="space-y-2">
			{#each sessions as session (session.id)}
				<div
					class="rounded-md border border-border bg-card p-4 transition-colors hover:bg-accent"
				>
					<div class="flex items-start justify-between">
						<div class="space-y-1">
							<div class="flex items-center gap-2">
								<h3 class="font-medium">{session.project_name}</h3>
								{#if session.git_branch}
									<span class="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground">
										{session.git_branch}
									</span>
								{/if}
							</div>
							<div class="flex gap-4 text-sm text-muted-foreground">
								<span>{formatDate(session.started_at)}</span>
								{#if session.duration_ms}
									<span>{formatDuration(session.duration_ms)}</span>
								{/if}
								<span>{session.message_count} messages</span>
								<span>{session.tool_use_count} tools</span>
							</div>
						</div>
						{#if session.claude_version}
							<div class="text-xs text-muted-foreground">
								{session.claude_version.split('-').slice(-2).join('-')}
							</div>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{/if}

	{@render children?.()}
</div>
