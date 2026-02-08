<script lang="ts">
	/**
	 * Recent Sessions List component
	 * Shows last 8-10 sessions with project, duration, and time ago
	 */
	interface Session {
		id: string;
		project: string;
		duration: number; // ms
		timestamp: number; // ms
		status: 'completed' | 'active';
	}

	interface RecentSessionsListProps {
		sessions: Session[];
		totalCount: number;
	}

	let { sessions, totalCount }: RecentSessionsListProps = $props();

	// Format duration
	function formatDuration(ms: number): string {
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h${minutes}m`;
		return `${minutes}m`;
	}

	// Format time ago
	function formatTimeAgo(timestamp: number): string {
		const now = Date.now();
		const diff = now - timestamp;
		const minutes = Math.floor(diff / (60 * 1000));
		const hours = Math.floor(diff / (60 * 60 * 1000));
		const days = Math.floor(diff / (24 * 60 * 60 * 1000));

		if (minutes < 60) return `${minutes}m`;
		if (hours < 24) return `${hours}h`;
		if (days === 1) return 'yday';
		const date = new Date(timestamp);
		return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
	}
</script>

<div class="flex flex-col gap-2">
	{#each sessions as session}
		<a
			href="/sessions/{session.id}"
			class="group flex items-center gap-3 rounded-md p-2 transition-colors hover:bg-accent"
		>
			<div
				class="h-2 w-2 rounded-full"
				class:bg-prism-emerald={session.status === 'active'}
				class:bg-muted-foreground={session.status === 'completed'}
				title={session.status === 'active' ? 'Active' : 'Completed'}
			></div>
			<div class="min-w-0 flex-1">
				<div class="truncate text-sm font-medium">{session.project}</div>
			</div>
			<div class="text-sm text-muted-foreground">{formatDuration(session.duration)}</div>
			<div class="text-sm text-muted-foreground">{formatTimeAgo(session.timestamp)}</div>
		</a>
	{/each}
	<div class="mt-2 text-center text-xs text-muted-foreground">
		Showing {sessions.length} of {totalCount}
	</div>
</div>
