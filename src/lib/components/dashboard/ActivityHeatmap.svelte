<script lang="ts">
	/**
	 * Activity Heatmap component (GitHub contribution style)
	 * Shows activity over 90 days with 5 intensity levels
	 */
	interface ActivityData {
		date: string; // YYYY-MM-DD
		count: number;
		level: 0 | 1 | 2 | 3 | 4;
	}

	interface ActivityHeatmapProps {
		data: ActivityData[];
	}

	let { data }: ActivityHeatmapProps = $props();

	// Group by weeks
	const weeks = $derived.by(() => {
		const result: ActivityData[][] = [];
		let currentWeek: ActivityData[] = [];

		data.forEach((day, i) => {
			currentWeek.push(day);
			if (currentWeek.length === 7 || i === data.length - 1) {
				result.push(currentWeek);
				currentWeek = [];
			}
		});

		return result;
	});

	// Get color class based on level
	function getLevelColor(level: 0 | 1 | 2 | 3 | 4): string {
		const colors = {
			0: 'bg-muted',
			1: 'bg-prism-emerald/20',
			2: 'bg-prism-emerald/40',
			3: 'bg-prism-emerald/60',
			4: 'bg-prism-emerald'
		};
		return colors[level];
	}

	// Format date for tooltip
	function formatDate(dateStr: string): string {
		const date = new Date(dateStr);
		return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' });
	}
</script>

<div class="space-y-3">
	<div class="flex gap-1 overflow-x-auto">
		{#each weeks as week}
			<div class="flex flex-col gap-1">
				{#each week as day}
					<div
						class="h-3 w-3 rounded-sm {getLevelColor(day.level)} transition-all hover:ring-2 hover:ring-prism-emerald/50"
						title="{formatDate(day.date)}: {day.count} sessions"
					></div>
				{/each}
			</div>
		{/each}
	</div>

	<div class="flex items-center gap-2 text-xs text-muted-foreground">
		<span>Less</span>
		<div class="flex gap-1">
			{#each [0, 1, 2, 3, 4] as level}
				<div class="h-3 w-3 rounded-sm {getLevelColor(level as 0 | 1 | 2 | 3 | 4)}"></div>
			{/each}
		</div>
		<span>More</span>
	</div>
</div>
