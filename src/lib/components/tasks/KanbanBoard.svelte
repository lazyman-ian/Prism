<script lang="ts">
	import type { Task } from '$lib/types/api';
	import TaskCard from './TaskCard.svelte';
	import { tasksStore } from '$lib/stores/tasks';

	let {
		tasks,
		onTaskClick
	}: {
		tasks: Task[];
		onTaskClick?: (task: Task) => void;
	} = $props();

	// Group tasks by status
	const tasksByStatus = $derived({
		pending: tasks.filter(t => t.status === 'pending'),
		in_progress: tasks.filter(t => t.status === 'in_progress'),
		completed: tasks.filter(t => t.status === 'completed')
	});

	// Column configurations
	const columns: Array<{
		key: Task['status'];
		title: string;
		color: string;
	}> = [
		{ key: 'pending', title: 'To Do', color: 'text-zinc-400' },
		{ key: 'in_progress', title: 'In Progress', color: 'text-prism-blue' },
		{ key: 'completed', title: 'Done', color: 'text-prism-emerald' }
	];

	// Handle drag start
	let draggedTask: Task | null = $state(null);

	function handleDragStart(task: Task) {
		draggedTask = task;
	}

	function handleDragEnd() {
		draggedTask = null;
	}

	function handleDragOver(event: DragEvent) {
		event.preventDefault();
	}

	async function handleDrop(event: DragEvent, targetStatus: Task['status']) {
		event.preventDefault();

		if (!draggedTask || draggedTask.status === targetStatus) {
			return;
		}

		// Check if task is blocked
		if (targetStatus === 'in_progress' && draggedTask.blocked_by.length > 0) {
			alert('Cannot move task: it is blocked by other tasks');
			return;
		}

		// Update task status
		await tasksStore.updateTaskStatus(draggedTask.id, targetStatus);
		draggedTask = null;
	}
</script>

<div class="grid h-full grid-cols-1 gap-4 md:grid-cols-3">
	{#each columns as column}
		<div class="flex flex-col">
			<!-- Column Header -->
			<div class="mb-4 flex items-center justify-between">
				<h3 class="text-sm font-semibold {column.color}">
					{column.title}
				</h3>
				<span class="text-xs text-muted-foreground">
					{tasksByStatus[column.key].length}
				</span>
			</div>

			<!-- Drop Zone -->
			<div
				class="flex min-h-[400px] flex-1 flex-col gap-3 rounded-lg border-2 border-dashed border-border bg-card/50 p-4 transition-colors"
				class:border-primary={draggedTask && draggedTask.status !== column.key}
				ondragover={handleDragOver}
				ondrop={(e) => handleDrop(e, column.key)}
			>
				{#each tasksByStatus[column.key] as task (task.id)}
					<div
						draggable={true}
						ondragstart={() => handleDragStart(task)}
						ondragend={handleDragEnd}
						class="cursor-move"
					>
						<TaskCard {task} onclick={() => onTaskClick?.(task)} />
					</div>
				{/each}

				{#if tasksByStatus[column.key].length === 0}
					<div class="flex flex-1 items-center justify-center text-center text-sm text-muted-foreground">
						<p>No tasks</p>
					</div>
				{/if}
			</div>
		</div>
	{/each}
</div>
