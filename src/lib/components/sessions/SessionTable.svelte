<script lang="ts">
	/**
	 * Session Table component for List View
	 * Displays sessions in a table format with sortable columns
	 */
	import type { SessionSummary } from '$lib/types/backend';
	import { Icon } from '$lib/components/icons';

	type SortColumn = 'project' | 'duration' | 'messages' | 'date';
	type SortDirection = 'asc' | 'desc';

	interface SessionTableProps {
		sessions: SessionSummary[];
		sortColumn?: SortColumn;
		sortDirection?: SortDirection;
		onSort?: (column: SortColumn) => void;
		projectColors?: Map<string, string>;
	}

	let { sessions, sortColumn = 'date', sortDirection = 'desc', onSort, projectColors = new Map() }: SessionTableProps = $props();

	// Get project color or default
	function getProjectColor(projectName: string): string {
		return projectColors.get(projectName) || '#8b5cf6';
	}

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
</script>

<div class="overflow-x-auto rounded-lg border border-border">
	<table class="w-full">
		<thead class="border-b border-border bg-muted/50">
			<tr>
				<th class="p-3 text-left text-sm font-medium"></th>
				<th class="p-3 text-left text-sm font-medium">
					<button
						onclick={() => onSort?.('project')}
						class="flex items-center gap-1 hover:text-foreground"
					>
						<span>Project</span>
						{#if sortColumn === 'project'}
							<Icon size={14}>
								{#snippet children()}
									{#if sortDirection === 'asc'}
										<path d="M12 5v14M5 12l7-7 7 7" />
									{:else}
										<path d="M12 19V5M5 12l7 7 7-7" />
									{/if}
								{/snippet}
							</Icon>
						{/if}
					</button>
				</th>
				<th class="p-3 text-left text-sm font-medium">
					<button
						onclick={() => onSort?.('duration')}
						class="flex items-center gap-1 hover:text-foreground"
					>
						<span>Duration</span>
						{#if sortColumn === 'duration'}
							<Icon size={14}>
								{#snippet children()}
									{#if sortDirection === 'asc'}
										<path d="M12 5v14M5 12l7-7 7 7" />
									{:else}
										<path d="M12 19V5M5 12l7 7 7-7" />
									{/if}
								{/snippet}
							</Icon>
						{/if}
					</button>
				</th>
				<th class="p-3 text-left text-sm font-medium">
					<button
						onclick={() => onSort?.('messages')}
						class="flex items-center gap-1 hover:text-foreground"
					>
						<span>Messages</span>
						{#if sortColumn === 'messages'}
							<Icon size={14}>
								{#snippet children()}
									{#if sortDirection === 'asc'}
										<path d="M12 5v14M5 12l7-7 7 7" />
									{:else}
										<path d="M12 19V5M5 12l7 7 7-7" />
									{/if}
								{/snippet}
							</Icon>
						{/if}
					</button>
				</th>
				<th class="p-3 text-left text-sm font-medium">Branch</th>
				<th class="p-3 text-left text-sm font-medium">
					<button
						onclick={() => onSort?.('date')}
						class="flex items-center gap-1 hover:text-foreground"
					>
						<span>Date</span>
						{#if sortColumn === 'date'}
							<Icon size={14}>
								{#snippet children()}
									{#if sortDirection === 'asc'}
										<path d="M12 5v14M5 12l7-7 7 7" />
									{:else}
										<path d="M12 19V5M5 12l7 7 7-7" />
									{/if}
								{/snippet}
							</Icon>
						{/if}
					</button>
				</th>
			</tr>
		</thead>
		<tbody>
			{#each sessions as session}
				<tr class="border-b border-border transition-colors hover:bg-accent">
					<td class="p-3">
						<div
							class="h-2 w-2 rounded-full"
							style="background-color: {getProjectColor(session.project_name)}; opacity: {session.ended_at ? 0.4 : 1}"
							title={session.ended_at ? 'Completed' : 'Active'}
						></div>
					</td>
					<td class="p-3">
						<a href="/sessions/{session.id}" class="hover:text-primary hover:underline">
							{session.project_name}
						</a>
					</td>
					<td class="p-3 text-sm text-muted-foreground">
						{formatDuration(session.duration_ms)}
					</td>
					<td class="p-3 text-sm text-muted-foreground">
						{session.message_count}
					</td>
					<td class="p-3 text-sm text-muted-foreground">
						{#if session.git_branch}
							<span class="inline-block rounded bg-primary/10 px-2 py-0.5 text-xs text-primary">
								{session.git_branch}
							</span>
						{:else}
							-
						{/if}
					</td>
					<td class="p-3 text-sm text-muted-foreground">
						{formatDate(session.started_at)}
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>

{#if sessions.length === 0}
	<div class="flex h-48 items-center justify-center text-muted-foreground">
		No sessions found
	</div>
{/if}
