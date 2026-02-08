<script lang="ts">
	/**
	 * KPI Card component for Dashboard
	 * Displays a metric with trend indicator and sparkline
	 */
	interface KPICardProps {
		title: string;
		value: string | number;
		trend?: number; // Percentage change
		trendLabel?: string; // e.g., "+12"
		sparkline?: number[]; // Mini chart data
	}

	let { title, value, trend, trendLabel, sparkline }: KPICardProps = $props();

	// Determine trend color
	const trendColor = $derived(
		trend === undefined ? 'text-muted-foreground' : trend >= 0 ? 'text-green-500' : 'text-red-500'
	);
	const trendIcon = $derived(trend === undefined ? '' : trend >= 0 ? '↑' : '↓');
</script>

<div class="rounded-lg border border-border bg-card p-6">
	<div class="text-sm font-medium text-muted-foreground">{title}</div>
	<div class="mt-2 flex items-baseline gap-2">
		<div class="text-3xl font-bold">{value}</div>
		{#if trend !== undefined}
			<div class="text-sm {trendColor}">
				{trendLabel}
				{trendIcon}{Math.abs(trend)}%
			</div>
		{/if}
	</div>
	{#if sparkline && sparkline.length > 0}
		<div class="mt-4 flex h-8 items-end gap-0.5">
			{#each sparkline as point}
				{@const height = (point / Math.max(...sparkline)) * 100}
				<div
					class="flex-1 rounded-sm bg-primary/20 transition-all hover:bg-primary/40"
					style:height="{height}%"
					title="Value: {point}"
				></div>
			{/each}
		</div>
	{/if}
</div>
