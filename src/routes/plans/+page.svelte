<script lang="ts">
	import { onMount } from 'svelte';
	import type { Plan } from '$lib/types/api';
	import PlanCard from '$lib/components/plans/PlanCard.svelte';
	import PlanViewer from '$lib/components/plans/PlanViewer.svelte';
	import { plansStore } from '$lib/stores/plans';
	import { Icon } from '$lib/components/icons';

	// Load plans from store
	let allPlans = $state<Plan[]>([]);
	let loading = $state(false);
	let error = $state<string | null>(null);

	// Subscribe to plans store
	$effect(() => {
		const unsubscribe = plansStore.subscribe(state => {
			allPlans = state.plans;
			loading = state.loading;
			error = state.error;
		});
		return unsubscribe;
	});

	// Load plans on mount
	onMount(() => {
		plansStore.loadPlans();
	});

	// Filter state
	let searchQuery = $state('');
	let selectedStatus = $state<Plan['status'] | null>(null);

	// Selected plan for viewer
	let selectedPlan = $state<Plan | null>(null);
	let viewerOpen = $state(false);

	// Filter plans
	let filteredPlans = $derived.by(() => {
		let result = [...allPlans];

		// Search filter
		if (searchQuery.trim()) {
			const query = searchQuery.toLowerCase();
			result = result.filter(
				p =>
					p.title.toLowerCase().includes(query) ||
					p.content.toLowerCase().includes(query)
			);
		}

		// Status filter
		if (selectedStatus) {
			result = result.filter(p => p.status === selectedStatus);
		}

		// Sort by created date (newest first)
		result.sort((a, b) => b.created_at - a.created_at);

		return result;
	});

	// Plan counts
	let planCounts = $derived({
		total: filteredPlans.length,
		draft: filteredPlans.filter(p => p.status === 'draft').length,
		approved: filteredPlans.filter(p => p.status === 'approved').length,
		in_progress: filteredPlans.filter(p => p.status === 'in_progress').length,
		completed: filteredPlans.filter(p => p.status === 'completed').length
	});

	// Handle plan click
	function handlePlanClick(plan: Plan) {
		selectedPlan = plan;
		viewerOpen = true;
	}

	// Status options
	const statusOptions: Array<{ value: Plan['status'] | null; label: string }> = [
		{ value: null, label: 'All Status' },
		{ value: 'draft', label: 'Draft' },
		{ value: 'approved', label: 'Approved' },
		{ value: 'in_progress', label: 'In Progress' },
		{ value: 'completed', label: 'Completed' }
	];
</script>

<svelte:head>
	<title>Plans - Claude Session Manager</title>
</svelte:head>

<div class="space-y-6">
	<!-- Loading State -->
	{#if loading}
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<div class="inline-block h-8 w-8 animate-spin rounded-full border-4 border-solid border-primary border-r-transparent"></div>
				<p class="mt-4 text-sm text-muted-foreground">Loading plans...</p>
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
				<h3 class="mt-4 text-lg font-medium">Failed to load plans</h3>
				<p class="mt-2 text-sm text-muted-foreground">{error}</p>
				<button
					onclick={() => plansStore.retry()}
					class="mt-4 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90"
				>
					Retry
				</button>
			</div>
		</div>
	{:else}
		<!-- Header -->
		<div class="flex items-center justify-between">
			<div>
				<h1 class="text-2xl font-bold">Implementation Plans</h1>
				<p class="mt-1 text-sm text-muted-foreground">
					{planCounts.total} plans · {planCounts.in_progress} in progress · {planCounts.completed} completed
				</p>
			</div>

			<!-- Refresh Button -->
			<button
				onclick={() => plansStore.loadPlans()}
				class="flex h-9 items-center gap-2 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent"
				title="Refresh plans"
			>
				<Icon size={16}>
					{#snippet children()}
						<path d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
					{/snippet}
				</Icon>
				<span>Refresh</span>
			</button>
		</div>

		<!-- Filters -->
		<div class="flex flex-col gap-4 rounded-lg border border-border bg-card p-4">
			<!-- Search -->
			<div class="relative">
				<input
					type="text"
					placeholder="Search plans..."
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

			<!-- Status Filter -->
			<div class="flex flex-wrap gap-3">
				<select
					bind:value={selectedStatus}
					class="h-9 rounded-md border border-border bg-background px-3 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
				>
					{#each statusOptions as option}
						<option value={option.value}>{option.label}</option>
					{/each}
				</select>

				<!-- Clear Filters -->
				{#if searchQuery || selectedStatus}
					<button
						onclick={() => {
							searchQuery = '';
							selectedStatus = null;
						}}
						class="h-9 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent"
					>
						Clear Filters
					</button>
				{/if}
			</div>
		</div>

		<!-- Plans Grid -->
		{#if filteredPlans.length === 0}
			<div class="flex h-64 items-center justify-center rounded-lg border border-border bg-card">
				<div class="text-center">
					<Icon size={48}>
						{#snippet children()}
							<path d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
						{/snippet}
					</Icon>
					<h3 class="mt-4 text-lg font-medium">No plans found</h3>
					<p class="mt-2 text-sm text-muted-foreground">
						{#if searchQuery || selectedStatus}
							Try adjusting your filters
						{:else}
							No implementation plans available
						{/if}
					</p>
				</div>
			</div>
		{:else}
			<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
				{#each filteredPlans as plan (plan.id)}
					<PlanCard {plan} onclick={() => handlePlanClick(plan)} />
				{/each}
			</div>
		{/if}
	{/if}
</div>

<!-- Plan Viewer Modal -->
<PlanViewer bind:plan={selectedPlan} bind:open={viewerOpen} />
