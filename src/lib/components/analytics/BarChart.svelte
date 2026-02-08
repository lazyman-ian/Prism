<script lang="ts">
	interface Props {
		data: number[];
		labels: string[];
		title?: string;
		color?: string;
		height?: number;
		horizontal?: boolean;
	}

	let {
		data,
		labels,
		title = '',
		color = 'rgb(71, 150, 227)', // prism-blue
		height = 200,
		horizontal = false
	}: Props = $props();

	const padding = { top: 20, right: 20, bottom: 60, left: 60 };
	const width = $derived(800);
	const chartWidth = $derived(width - padding.left - padding.right);
	const chartHeight = $derived(height - padding.top - padding.bottom);

	const maxValue = $derived(Math.max(...data, 0));

	// Format number for display
	function formatNumber(num: number): string {
		if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
		if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
		return num.toString();
	}

	// Calculate bar positions and dimensions
	const bars = $derived(
		data.map((value, i) => {
			if (horizontal) {
				const barHeight = chartHeight / data.length;
				const barWidth = (value / maxValue) * chartWidth;
				return {
					x: padding.left,
					y: padding.top + i * barHeight,
					width: barWidth,
					height: barHeight * 0.8,
					value
				};
			} else {
				const barWidth = chartWidth / data.length;
				const barHeight = (value / maxValue) * chartHeight;
				return {
					x: padding.left + i * barWidth,
					y: padding.top + chartHeight - barHeight,
					width: barWidth * 0.8,
					height: barHeight,
					value
				};
			}
		})
	);

	// Y-axis labels (for vertical bars)
	const yAxisLabels = $derived(() => {
		if (horizontal) return [];
		const labelCount = 5;
		const labels = [];
		for (let i = 0; i < labelCount; i++) {
			const value = (maxValue * i) / (labelCount - 1);
			const y = padding.top + chartHeight - (value / maxValue) * chartHeight;
			labels.push({ value: Math.round(value), y });
		}
		return labels;
	});
</script>

<div class="w-full">
	{#if title}
		<h3 class="mb-2 text-sm font-medium">{title}</h3>
	{/if}
	<svg {width} {height} class="overflow-visible">
		<!-- Grid lines (vertical bars only) -->
		{#if !horizontal}
			{#each yAxisLabels() as label}
				<line
					x1={padding.left}
					y1={label.y}
					x2={padding.left + chartWidth}
					y2={label.y}
					stroke="currentColor"
					stroke-opacity="0.1"
					stroke-dasharray="2,2"
				/>
			{/each}
		{/if}

		<!-- Y-axis labels (vertical bars) -->
		{#if !horizontal}
			{#each yAxisLabels() as label}
				<text
					x={padding.left - 10}
					y={label.y}
					text-anchor="end"
					dominant-baseline="middle"
					class="fill-muted-foreground text-[10px]"
				>
					{formatNumber(label.value)}
				</text>
			{/each}
		{/if}

		<!-- Bars -->
		{#each bars as bar, i}
			<rect
				x={bar.x}
				y={bar.y}
				width={bar.width}
				height={bar.height}
				fill={color}
				rx="2"
				class="hover:opacity-80 transition-all"
			/>
			<title>{labels[i]}: {formatNumber(bar.value)}</title>
		{/each}

		<!-- X-axis labels (vertical bars) -->
		{#if !horizontal}
			{#each labels as label, i}
				{@const x = padding.left + (i + 0.4) * (chartWidth / data.length)}
				<text
					x={x}
					y={padding.top + chartHeight + 20}
					text-anchor="middle"
					class="fill-muted-foreground text-[10px]"
					transform="rotate(45, {x}, {padding.top + chartHeight + 20})"
				>
					{label}
				</text>
			{/each}
		{/if}

		<!-- Y-axis labels (horizontal bars) -->
		{#if horizontal}
			{#each labels as label, i}
				{@const y = padding.top + i * (chartHeight / data.length) + (chartHeight / data.length) * 0.5}
				<text
					x={padding.left - 10}
					y={y}
					text-anchor="end"
					dominant-baseline="middle"
					class="fill-muted-foreground text-[10px]"
				>
					{label}
				</text>
			{/each}
		{/if}

		<!-- X-axis labels (horizontal bars) -->
		{#if horizontal}
			{@const xLabels = [0, maxValue / 2, maxValue]}
			{#each xLabels as value}
				{@const x = padding.left + (value / maxValue) * chartWidth}
				<text
					x={x}
					y={padding.top + chartHeight + 20}
					text-anchor="middle"
					class="fill-muted-foreground text-[10px]"
				>
					{formatNumber(value)}
				</text>
			{/each}
		{/if}
	</svg>
</div>
