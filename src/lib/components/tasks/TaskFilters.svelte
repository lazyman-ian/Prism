<script lang="ts">
	import type { Task } from '$lib/types/api';
	import { Icon } from '$lib/components/icons';

	let {
		tasks,
		searchQuery = $bindable(''),
		selectedStatus = $bindable<Task['status'] | null>(null),
		selectedOwner = $bindable<string | null>(null)
	}: {
		tasks: Task[];
		searchQuery?: string;
		selectedStatus?: Task['status'] | null;
		selectedOwner?: string | null;
	} = $props();

	// Get unique owners
	const owners = $derived(
		Array.from(new Set(tasks.map(t => t.owner).filter((o): o is string => !!o))).sort()
	);

	// Status options
	const statusOptions: Array<{ value: Task['status'] | null; label: string }> = [
		{ value: null, label: 'All Status' },
		{ value: 'pending', label: 'Pending' },
		{ value: 'in_progress', label: 'In Progress' },
		{ value: 'completed', label: 'Completed' }
	];
</script>

<div class="flex flex-col gap-4 rounded-lg border border-border bg-card p-4">
	<!-- Search -->
	<div class="relative">
		<input
			type="text"
			placeholder="Search tasks..."
			bind:value={searchQuery}
			class="h-9 w-full rounded-md border border-border bg-background px-3 pr-10 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		/>
		<div class="absolute right-3 top-1/2 -translate-y-1/2 text-muted-foreground">
			<Icon size={16}>
				{#snippet children()}
					<path d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
				{/snippet}
			</Icon>
		</div>
	</div>

	<!-- Filters -->
	<div class="flex flex-wrap gap-3">
		<!-- Status Filter -->
		<select
			bind:value={selectedStatus}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			{#each statusOptions as option}
				<option value={option.value}>{option.label}</option>
			{/each}
		</select>

		<!-- Owner Filter -->
		<select
			bind:value={selectedOwner}
			class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
		>
			<option value={null}>All Owners</option>
			{#each owners as owner}
				<option value={owner}>{owner}</option>
			{/each}
			<option value="unassigned">Unassigned</option>
		</select>

		<!-- Clear Filters -->
		{#if searchQuery || selectedStatus || selectedOwner}
			<button
				onclick={() => {
					searchQuery = '';
					selectedStatus = null;
					selectedOwner = null;
				}}
				class="h-9 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent"
			>
				Clear Filters
			</button>
		{/if}
	</div>
</div>
