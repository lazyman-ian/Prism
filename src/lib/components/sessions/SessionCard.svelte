<script lang="ts">
	/**
	 * Session Card component for Card View
	 * Displays session summary in a card format
	 */
	import type { SessionSummary } from '$lib/types/backend';
	import { formatDurationCompact, formatRelativeDate } from '$lib/utils/format';

	interface SessionCardProps {
		session: SessionSummary;
		projectColor?: string;
	}

	let { session, projectColor = '#8b5cf6' }: SessionCardProps = $props();

	// Dot opacity: 100% for active, 40% for ended
	let dotOpacity = $derived(session.ended_at ? 0.4 : 1);
</script>

<a
	href="/sessions/{session.id}"
	class="block rounded-lg border border-border bg-card p-4 transition-colors hover:bg-accent"
>
	<div class="flex items-start gap-3">
		<div
			class="h-2 w-2 rounded-full mt-1.5"
			style="background-color: {projectColor}; opacity: {dotOpacity}"
			title={session.ended_at ? 'Completed' : 'Active'}
		></div>
		<div class="min-w-0 flex-1">
			<h3 class="truncate font-medium">{session.project_name}</h3>
			<div class="mt-2 flex items-center gap-4 text-sm text-muted-foreground">
				<span>{formatDurationCompact(session.duration_ms)}</span>
				<span>{session.message_count} msgs</span>
			</div>
			{#if session.git_branch}
				<div class="mt-2">
					<span class="inline-block rounded bg-primary/10 px-2 py-0.5 text-xs text-primary">
						{session.git_branch}
					</span>
				</div>
			{/if}
			{#if session.top_tools && session.top_tools.length > 0}
				<div class="mt-2 flex flex-wrap gap-1">
					{#each session.top_tools as tool}
						<span class="inline-block rounded bg-muted/50 px-1.5 py-0.5 text-xs text-muted-foreground">
							{tool}
						</span>
					{/each}
				</div>
			{/if}
			<div class="mt-2 text-xs text-muted-foreground">
				{formatRelativeDate(session.started_at)}
			</div>
		</div>
	</div>
</a>
