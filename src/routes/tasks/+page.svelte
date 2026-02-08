<script lang="ts">
	import { onMount } from 'svelte';
	import type { Task } from '$lib/types/api';
	import KanbanBoard from '$lib/components/tasks/KanbanBoard.svelte';
	import TaskDetailModal from '$lib/components/tasks/TaskDetailModal.svelte';
	import TaskFilters from '$lib/components/tasks/TaskFilters.svelte';
	import { tasksStore } from '$lib/stores/tasks';
	import { Icon } from '$lib/components/icons';

	// Load tasks from store
	let allTasks = $state<Task[]>([]);
	let loading = $state(false);
	let error = $state<string | null>(null);

	// Subscribe to tasks store
	$effect(() => {
		const unsubscribe = tasksStore.subscribe(state => {
			allTasks = state.tasks;
			loading = state.loading;
			error = state.error;
		});
		return unsubscribe;
	});

	// Load tasks on mount
	onMount(() => {
		tasksStore.loadTasks();
	});

	// Filter state
	let searchQuery = $state('');
	let selectedStatus = $state<Task['status'] | null>(null);
	let selectedOwner = $state<string | null>(null);

	// Selected task for detail modal
	let selectedTask = $state<Task | null>(null);
	let modalOpen = $state(false);

	// Filter tasks
	let filteredTasks = $derived.by(() => {
		let result = [...allTasks];

		// Search filter
		if (searchQuery.trim()) {
			const query = searchQuery.toLowerCase();
			result = result.filter(
				t =>
					t.subject.toLowerCase().includes(query) ||
					t.description.toLowerCase().includes(query)
			);
		}

		// Status filter
		if (selectedStatus) {
			result = result.filter(t => t.status === selectedStatus);
		}

		// Owner filter
		if (selectedOwner) {
			if (selectedOwner === 'unassigned') {
				result = result.filter(t => !t.owner);
			} else {
				result = result.filter(t => t.owner === selectedOwner);
			}
		}

		return result;
	});

	// Task counts
	let taskCounts = $derived({
		total: filteredTasks.length,
		pending: filteredTasks.filter(t => t.status === 'pending').length,
		in_progress: filteredTasks.filter(t => t.status === 'in_progress').length,
		completed: filteredTasks.filter(t => t.status === 'completed').length
	});

	// Handle task click
	function handleTaskClick(task: Task) {
		selectedTask = task;
		modalOpen = true;
	}
</script>

<svelte:head>
	<title>Tasks - Claude Session Manager</title>
</svelte:head>

<div class="space-y-6">
	<!-- Loading State -->
	{#if loading}
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<div class="inline-block h-8 w-8 animate-spin rounded-full border-4 border-solid border-primary border-r-transparent"></div>
				<p class="mt-4 text-sm text-muted-foreground">Loading tasks...</p>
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
				<h3 class="mt-4 text-lg font-medium">Failed to load tasks</h3>
				<p class="mt-2 text-sm text-muted-foreground">{error}</p>
				<button
					onclick={() => tasksStore.retry()}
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
				<h1 class="text-2xl font-bold">Tasks</h1>
				<p class="mt-1 text-sm text-muted-foreground">
					{taskCounts.total} tasks total · {taskCounts.pending} pending · {taskCounts.in_progress} in progress · {taskCounts.completed} completed
				</p>
			</div>

			<!-- Refresh Button -->
			<button
				onclick={() => tasksStore.loadTasks()}
				class="flex h-9 items-center gap-2 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent"
				title="Refresh tasks"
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
		<TaskFilters
			tasks={allTasks}
			bind:searchQuery
			bind:selectedStatus
			bind:selectedOwner
		/>

		<!-- Kanban Board -->
		{#if filteredTasks.length === 0}
			<div class="flex h-64 items-center justify-center rounded-lg border border-border bg-card">
				<div class="text-center">
					<Icon size={48}>
						{#snippet children()}
							<path d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" />
						{/snippet}
					</Icon>
					<h3 class="mt-4 text-lg font-medium">No tasks found</h3>
					<p class="mt-2 text-sm text-muted-foreground">
						{#if searchQuery || selectedStatus || selectedOwner}
							Try adjusting your filters
						{:else}
							No tasks available
						{/if}
					</p>
				</div>
			</div>
		{:else}
			<KanbanBoard tasks={filteredTasks} onTaskClick={handleTaskClick} />
		{/if}
	{/if}
</div>

<!-- Task Detail Modal -->
<TaskDetailModal bind:task={selectedTask} bind:open={modalOpen} />
