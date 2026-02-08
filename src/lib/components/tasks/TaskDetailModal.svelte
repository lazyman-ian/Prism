<script lang="ts">
	import type { Task } from '$lib/types/api';
	import Dialog from '$lib/components/ui/dialog/dialog.svelte';
	import DialogContent from '$lib/components/ui/dialog/dialog-content.svelte';
	import DialogHeader from '$lib/components/ui/dialog/dialog-header.svelte';
	import DialogTitle from '$lib/components/ui/dialog/dialog-title.svelte';
	import DialogDescription from '$lib/components/ui/dialog/dialog-description.svelte';
	import Badge from '$lib/components/ui/badge/badge.svelte';
	import { Icon } from '$lib/components/icons';
	import { tasksStore } from '$lib/stores/tasks';

	let {
		task = $bindable(null),
		open = $bindable(false)
	}: {
		task?: Task | null;
		open?: boolean;
	} = $props();

	// Format timestamp
	function formatFullDate(timestamp: number): string {
		return new Date(timestamp).toLocaleString();
	}

	// Status options
	const statusOptions: Task['status'][] = ['pending', 'in_progress', 'completed'];

	// Handle status change
	async function handleStatusChange(newStatus: Task['status']) {
		if (!task) return;

		// Check if task is blocked when moving to in_progress
		if (newStatus === 'in_progress' && task.blocked_by.length > 0) {
			alert('Cannot start task: it is blocked by other tasks');
			return;
		}

		await tasksStore.updateTaskStatus(task.id, newStatus);
		task = { ...task, status: newStatus, updated_at: Date.now() };
	}

	// Status color mapping
	const statusColor: Record<Task['status'], 'default' | 'secondary' | 'outline'> = {
		pending: 'outline',
		in_progress: 'secondary',
		completed: 'default'
	};
</script>

<Dialog bind:open>
	<DialogContent class="max-w-2xl">
		{#if task}
			<DialogHeader>
				<DialogTitle>{task.subject}</DialogTitle>
				<DialogDescription>Task details and status management</DialogDescription>
			</DialogHeader>

			<div class="space-y-6">
				<!-- Status -->
				<div>
					<h4 class="mb-2 text-sm font-medium">Status</h4>
					<div class="flex gap-2">
						{#each statusOptions as status}
							<button
								onclick={() => handleStatusChange(status)}
								disabled={status === 'in_progress' && task.blocked_by.length > 0}
								class="rounded-md px-3 py-1.5 text-sm transition-colors disabled:cursor-not-allowed disabled:opacity-50 {task.status !== status ? 'hover:bg-secondary/80' : ''}"
								class:bg-primary={task.status === status}
								class:text-primary-foreground={task.status === status}
								class:bg-secondary={task.status !== status}
							>
								{status.replace('_', ' ')}
							</button>
						{/each}
					</div>
				</div>

				<!-- Description -->
				<div>
					<h4 class="mb-2 text-sm font-medium">Description</h4>
					<p class="text-sm text-muted-foreground">
						{task.description}
					</p>
				</div>

				<!-- Owner -->
				<div>
					<h4 class="mb-2 text-sm font-medium">Owner</h4>
					<div class="flex items-center gap-2 text-sm">
						<Icon size={16}>
							{#snippet children()}
								<path d="M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z" />
							{/snippet}
						</Icon>
						<span>{task.owner || 'Unassigned'}</span>
					</div>
				</div>

				<!-- Blocked By -->
				{#if task.blocked_by.length > 0}
					<div>
						<h4 class="mb-2 text-sm font-medium">Blocked By</h4>
						<div class="flex flex-wrap gap-2">
							{#each task.blocked_by as blockerId}
								<Badge variant="destructive" class="text-xs">
									{blockerId}
								</Badge>
							{/each}
						</div>
						<p class="mt-2 text-xs text-destructive">
							<Icon size={12} class="inline">
								{#snippet children()}
									<path d="M12 2L2 22h20L12 2zm1 15h-2v2h2v-2zm0-8h-2v6h2V9z" />
								{/snippet}
							</Icon>
							This task is blocked and cannot be started until the blocking tasks are completed.
						</p>
					</div>
				{/if}

				<!-- Metadata -->
				<div class="grid grid-cols-2 gap-4 rounded-lg border border-border bg-card p-4">
					<div>
						<h4 class="mb-1 text-xs font-medium text-muted-foreground">Created</h4>
						<p class="text-sm">{formatFullDate(task.created_at)}</p>
					</div>
					<div>
						<h4 class="mb-1 text-xs font-medium text-muted-foreground">Last Updated</h4>
						<p class="text-sm">{formatFullDate(task.updated_at)}</p>
					</div>
					<div>
						<h4 class="mb-1 text-xs font-medium text-muted-foreground">Task ID</h4>
						<p class="text-sm font-mono">{task.id}</p>
					</div>
					<div>
						<h4 class="mb-1 text-xs font-medium text-muted-foreground">Current Status</h4>
						<Badge variant={statusColor[task.status]} class="mt-1">
							{task.status.replace('_', ' ')}
						</Badge>
					</div>
				</div>
			</div>
		{/if}
	</DialogContent>
</Dialog>
