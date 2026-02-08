<script lang="ts">
	import type { Session } from '$lib/types/backend';
	import { Icon } from '$lib/components/icons';
	import { formatDuration, formatDateTime } from '$lib/utils/format';

	interface SessionMetadataProps {
		session: Session;
	}

	let { session }: SessionMetadataProps = $props();

	const messageStats = $derived({
		total: session.messages.length,
		user: session.messages.filter(m => m.type === 'user').length,
		assistant: session.messages.filter(m => m.type === 'assistant').length
	});

	const toolStats = $derived({
		total: session.tool_uses.length,
		successful: session.tool_uses.filter(t => t.success === true).length,
		failed: session.tool_uses.filter(t => t.success === false).length,
		unknown: session.tool_uses.filter(t => t.success === null).length
	});

	const topTools = $derived.by(() => {
		const toolCounts = new Map<string, number>();
		session.tool_uses.forEach(t => {
			toolCounts.set(t.tool_name, (toolCounts.get(t.tool_name) || 0) + 1);
		});
		return Array.from(toolCounts.entries())
			.sort((a, b) => b[1] - a[1])
			.slice(0, 5);
	});

	const fileChangesCount = $derived(session.file_changes.length);
</script>

<div class="space-y-4">
	<!-- Session Info Card -->
	<div class="rounded-lg border border-border bg-card p-4">
		<h3 class="mb-3 text-sm font-semibold">Session Info</h3>
		<div class="space-y-3">
			<div>
				<div class="flex items-center gap-2 text-xs text-muted-foreground">
					<Icon size={14}>
						{#snippet children()}
							<path d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
						{/snippet}
					</Icon>
					<span>Duration</span>
				</div>
				<p class="mt-1 text-sm font-medium">{formatDuration(session.duration_ms)}</p>
			</div>

			<div>
				<div class="flex items-center gap-2 text-xs text-muted-foreground">
					<Icon size={14}>
						{#snippet children()}
							<path d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
						{/snippet}
					</Icon>
					<span>Started</span>
				</div>
				<p class="mt-1 text-sm font-medium">{formatDateTime(session.started_at)}</p>
			</div>

			{#if session.ended_at}
				<div>
					<div class="flex items-center gap-2 text-xs text-muted-foreground">
						<Icon size={14}>
							{#snippet children()}
								<path d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
							{/snippet}
						</Icon>
						<span>Ended</span>
					</div>
					<p class="mt-1 text-sm font-medium">{formatDateTime(session.ended_at)}</p>
				</div>
			{/if}

			{#if session.claude_version}
				<div>
					<div class="flex items-center gap-2 text-xs text-muted-foreground">
						<Icon size={14}>
							{#snippet children()}
								<path
									d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z"
								/>
							{/snippet}
						</Icon>
						<span>Model</span>
					</div>
					<p class="mt-1 text-sm font-medium font-mono">{session.claude_version}</p>
				</div>
			{/if}

			{#if session.project_path}
				<div>
					<div class="flex items-center gap-2 text-xs text-muted-foreground">
						<Icon size={14}>
							{#snippet children()}
								<path d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
							{/snippet}
						</Icon>
						<span>Path</span>
					</div>
					<p class="mt-1 text-xs font-mono text-muted-foreground break-all">
						{session.project_path}
					</p>
				</div>
			{/if}
		</div>
	</div>

	<!-- Message Stats Card -->
	<div class="rounded-lg border border-border bg-card p-4">
		<h3 class="mb-3 text-sm font-semibold">Messages</h3>
		<div class="space-y-2">
			<div class="flex justify-between text-sm">
				<span class="text-muted-foreground">Total</span>
				<span class="font-medium">{messageStats.total}</span>
			</div>
			<div class="flex justify-between text-sm">
				<span class="text-muted-foreground">User</span>
				<span class="font-medium">{messageStats.user}</span>
			</div>
			<div class="flex justify-between text-sm">
				<span class="text-muted-foreground">Assistant</span>
				<span class="font-medium">{messageStats.assistant}</span>
			</div>
		</div>
	</div>

	<!-- Tool Stats Card -->
	<div class="rounded-lg border border-border bg-card p-4">
		<h3 class="mb-3 text-sm font-semibold">Tool Calls</h3>
		<div class="space-y-2">
			<div class="flex justify-between text-sm">
				<span class="text-muted-foreground">Total</span>
				<span class="font-medium">{toolStats.total}</span>
			</div>
			{#if toolStats.total > 0}
				<div class="flex justify-between text-sm">
					<span class="text-muted-foreground">Success</span>
					<span class="font-medium text-prism-emerald">{toolStats.successful}</span>
				</div>
				{#if toolStats.failed > 0}
					<div class="flex justify-between text-sm">
						<span class="text-muted-foreground">Failed</span>
						<span class="font-medium text-red-500">{toolStats.failed}</span>
					</div>
				{/if}
			{/if}
		</div>

		{#if topTools.length > 0}
			<div class="mt-4">
				<h4 class="mb-2 text-xs font-medium text-muted-foreground">Top Tools</h4>
				<div class="space-y-1">
					{#each topTools as [tool, count]}
						<div class="flex items-center justify-between text-xs">
							<span class="font-mono">{tool}</span>
							<span class="text-muted-foreground">{count}</span>
						</div>
					{/each}
				</div>
			</div>
		{/if}
	</div>

	<!-- File Changes Card -->
	{#if fileChangesCount > 0}
		<div class="rounded-lg border border-border bg-card p-4">
			<h3 class="mb-3 text-sm font-semibold">File Changes</h3>
			<div class="flex items-center gap-2">
				<Icon size={14}>
					{#snippet children()}
						<path
							d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
						/>
					{/snippet}
				</Icon>
				<span class="text-sm font-medium">{fileChangesCount} files modified</span>
			</div>

			{#if fileChangesCount <= 10}
				<div class="mt-3 space-y-1">
					{#each session.file_changes as file}
						<div class="text-xs font-mono text-muted-foreground truncate" title={file}>
							{file}
						</div>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</div>
