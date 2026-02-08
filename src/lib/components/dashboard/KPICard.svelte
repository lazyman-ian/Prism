<script lang="ts">
	import { Icon, iconPaths } from '$lib/components/icons';
	import type { IconName } from '$lib/components/icons';

	/**
	 * Enhanced KPI Card component for Dashboard
	 * Based on reference project's StatCard design
	 */
	type PrismColor = 'prism-purple' | 'prism-blue' | 'prism-emerald' | 'prism-peach';

	interface KPICardProps {
		title: string;
		value: string | number;
		icon?: IconName; // Icon name from iconPaths
		iconColor?: PrismColor; // Brand color for icon
		change?: string; // e.g., "+12%", "-3", "All synced"
		changeType?: 'positive' | 'negative' | 'neutral'; // Change indicator type
		subtitle?: string; // e.g., "from last hour", "vs. peak"
		sparkline?: number[]; // Mini chart data (optional, kept for backward compatibility)
	}

	let { title, value, icon, iconColor, change, changeType = 'neutral', subtitle, sparkline }: KPICardProps = $props();

	const iconColorMap: Record<PrismColor, string> = {
		'prism-purple': 'bg-prism-purple/10 text-prism-purple',
		'prism-blue': 'bg-prism-blue/10 text-prism-blue',
		'prism-emerald': 'bg-prism-emerald/10 text-prism-emerald',
		'prism-peach': 'bg-prism-peach/10 text-prism-peach'
	};

	const iconClasses = $derived(iconColor ? iconColorMap[iconColor] : 'bg-secondary text-muted-foreground');

	type IconPathType = typeof iconPaths;

	// Determine change color based on type
	const changeColor = $derived(
		changeType === 'positive' ? 'text-prism-emerald' :
		changeType === 'negative' ? 'text-destructive' :
		'text-muted-foreground'
	);
</script>

<div class="rounded-lg border border-border bg-card p-4">
	<div class="flex items-start justify-between">
		<div class="flex flex-col gap-1">
			<span class="text-xs font-medium text-muted-foreground">{title}</span>
			<span class="text-2xl font-bold tracking-tight text-foreground">{value}</span>
		</div>
		{#if icon && icon in iconPaths}
			<div class="rounded-md p-2 {iconClasses}">
				<Icon size={16}>
					{#snippet children()}
						<path d={iconPaths[icon as keyof IconPathType]} />
					{/snippet}
				</Icon>
			</div>
		{/if}
	</div>
	<div class="mt-2 flex items-center gap-2">
		{#if change}
			<span class="text-xs font-medium {changeColor}">
				{change}
			</span>
		{/if}
		{#if subtitle}
			<span class="text-xs text-muted-foreground">{subtitle}</span>
		{/if}
	</div>
	{#if sparkline && sparkline.length > 0}
		<div class="mt-3 flex h-8 items-end gap-0.5">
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
