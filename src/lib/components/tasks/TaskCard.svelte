<script lang="ts">
	import type { Task } from '$lib/types/api';
	import Badge from '$lib/components/ui/badge/badge.svelte';
	import { Icon } from '$lib/components/icons';

	let {
		task,
		onclick
	}: {
		task: Task;
		onclick?: () => void;
	} = $props();

	// Format timestamp
	function formatDate(timestamp: number): string {
		const date = new Date(timestamp);
		const now = Date.now();
		const diff = now - timestamp;

		const minutes = Math.floor(diff / 60000);
		const hours = Math.floor(diff / 3600000);
		const days = Math.floor(diff / 86400000);

		if (minutes < 60) return `${minutes}m ago`;
		if (hours < 24) return `${hours}h ago`;
		if (days < 7) return `${days}d ago`;

		return date.toLocaleDateString();
	}

	// Status color mapping
	const statusColor: Record<Task['status'], 'default' | 'secondary' | 'outline'> = {
		pending: 'outline',
		in_progress: 'secondary',
		completed: 'default'
	};

	// Truncate description
	const truncatedDesc = $derived(
		task.description.length > 120
			? task.description.substring(0, 120) + '...'
			: task.description
	);
</script>

<button
	onclick={onclick}
	class="w-full rounded-lg border border-border bg-card p-4 text-left transition-colors hover:bg-accent"
>
	<!-- Header -->
	<div class="mb-2 flex items-start justify-between gap-2">
		<h3 class="flex-1 text-sm font-medium text-card-foreground">
			{task.subject}
		</h3>
		<Badge variant={statusColor[task.status]} class="shrink-0 text-xs">
			{task.status.replace('_', ' ')}
		</Badge>
	</div>

	<!-- Description -->
	<p class="mb-3 text-xs text-muted-foreground">
		{truncatedDesc}
	</p>

	<!-- Footer -->
	<div class="flex items-center justify-between gap-2 text-xs">
		<!-- Owner -->
		<div class="flex items-center gap-1.5 text-muted-foreground">
			<Icon size={12}>
				{#snippet children()}
					<path d="M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z" />
				{/snippet}
			</Icon>
			<span>{task.owner || 'Unassigned'}</span>
		</div>

		<!-- Updated time -->
		<span class="text-muted-foreground">
			{formatDate(task.updated_at)}
		</span>
	</div>

	<!-- Blocked badge -->
	{#if task.blocked_by.length > 0}
		<div class="mt-2 flex items-center gap-1.5">
			<Badge variant="destructive" class="text-xs">
				<Icon size={10}>
					{#snippet children()}
						<path d="M12 2L2 22h20L12 2zm1 15h-2v2h2v-2zm0-8h-2v6h2V9z" />
					{/snippet}
				</Icon>
				<span>Blocked by {task.blocked_by.length}</span>
			</Badge>
		</div>
	{/if}
</button>
