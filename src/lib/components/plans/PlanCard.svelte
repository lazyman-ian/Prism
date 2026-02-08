<script lang="ts">
	import type { Plan } from '$lib/types/api';
	import Badge from '$lib/components/ui/badge/badge.svelte';
	import { Icon } from '$lib/components/icons';

	let {
		plan,
		onclick
	}: {
		plan: Plan;
		onclick?: () => void;
	} = $props();

	// Format timestamp
	function formatDate(timestamp: number): string {
		const date = new Date(timestamp);
		return date.toLocaleDateString();
	}

	// Status color mapping
	const statusColor: Record<Plan['status'], 'default' | 'secondary' | 'outline' | 'destructive'> = {
		draft: 'outline',
		approved: 'secondary',
		in_progress: 'default',
		completed: 'default'
	};

	// Extract preview from content (first 150 chars)
	const preview = $derived(
		plan.content
			.replace(/^#.*$/gm, '') // Remove markdown headers
			.replace(/\n+/g, ' ') // Replace newlines with spaces
			.trim()
			.substring(0, 150) + '...'
	);

	// Count tasks in plan
	const taskCount = $derived(
		(plan.content.match(/- \[.\]/g) || []).length
	);

	const completedCount = $derived(
		(plan.content.match(/- \[x\]/gi) || []).length
	);
</script>

<button
	onclick={onclick}
	class="w-full rounded-lg border border-border bg-card p-6 text-left transition-colors hover:bg-accent"
>
	<!-- Header -->
	<div class="mb-3 flex items-start justify-between gap-3">
		<h3 class="flex-1 text-base font-semibold text-card-foreground">
			{plan.title}
		</h3>
		<Badge variant={statusColor[plan.status]} class="shrink-0">
			{plan.status.replace('_', ' ')}
		</Badge>
	</div>

	<!-- Preview -->
	<p class="mb-4 text-sm text-muted-foreground">
		{preview}
	</p>

	<!-- Footer -->
	<div class="flex items-center justify-between gap-4 text-xs text-muted-foreground">
		<!-- Date -->
		<div class="flex items-center gap-1.5">
			<Icon size={12}>
				{#snippet children()}
					<path d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
				{/snippet}
			</Icon>
			<span>{formatDate(plan.created_at)}</span>
		</div>

		<!-- Task progress -->
		{#if taskCount > 0}
			<div class="flex items-center gap-1.5">
				<Icon size={12}>
					{#snippet children()}
						<path d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4" />
					{/snippet}
				</Icon>
				<span>{completedCount}/{taskCount} tasks</span>
			</div>
		{/if}

		<!-- File path -->
		<div class="flex items-center gap-1.5 text-xs font-mono">
			<Icon size={12}>
				{#snippet children()}
					<path d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
				{/snippet}
			</Icon>
			<span class="truncate">{plan.file_path.split('/').pop()}</span>
		</div>
	</div>
</button>
