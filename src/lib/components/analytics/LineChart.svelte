<script lang="ts">
	interface Props {
		data: number[];
		labels: string[];
		title?: string;
		color?: string;
		height?: number;
		showGrid?: boolean;
		showDots?: boolean;
	}

	let {
		data,
		labels,
		title = '',
		color = 'rgb(71, 150, 227)', // prism-blue
		height = 200,
		showGrid = true,
		showDots = true
	}: Props = $props();

	// Calculate chart dimensions
	const padding = { top: 20, right: 20, bottom: 40, left: 50 };
	const width = $derived(800);
	const chartWidth = $derived(width - padding.left - padding.right);
	const chartHeight = $derived(height - padding.top - padding.bottom);

	// Data processing
	const maxValue = $derived(Math.max(...data, 0));
	const minValue = $derived(Math.min(...data, 0));
	const range = $derived(maxValue - minValue || 1);

	// Generate points for the line path
	const points = $derived(
		data.map((value, i) => {
			const x = padding.left + (i / (data.length - 1 || 1)) * chartWidth;
			const y = padding.top + chartHeight - ((value - minValue) / range) * chartHeight;
			return { x, y, value };
		})
	);

	// Generate SVG path for the line
	const linePath = $derived(
		points
			.map((p, i) => {
				if (i === 0) return `M ${p.x} ${p.y}`;
				return `L ${p.x} ${p.y}`;
			})
			.join(' ')
	);

	// Generate area path (for gradient fill)
	const areaPath = $derived(
		linePath +
			` L ${points[points.length - 1]?.x ?? 0} ${padding.top + chartHeight} L ${padding.left} ${padding.top + chartHeight} Z`
	);

	// Y-axis labels
	const yAxisLabels = $derived(() => {
		const labelCount = 5;
		const labels = [];
		for (let i = 0; i < labelCount; i++) {
			const value = minValue + (range * i) / (labelCount - 1);
			const y = padding.top + chartHeight - ((value - minValue) / range) * chartHeight;
			labels.push({ value: Math.round(value), y });
		}
		return labels;
	});

	// Format number for display
	function formatNumber(num: number): string {
		if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
		if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
		return num.toString();
	}
</script>

<div class="w-full">
	{#if title}
		<h3 class="mb-2 text-sm font-medium">{title}</h3>
	{/if}
	<svg {width} {height} class="overflow-visible">
		<defs>
			<linearGradient id="lineGradient" x1="0%" y1="0%" x2="0%" y2="100%">
				<stop offset="0%" style="stop-color:{color};stop-opacity:0.2" />
				<stop offset="100%" style="stop-color:{color};stop-opacity:0" />
			</linearGradient>
		</defs>

		<!-- Grid lines -->
		{#if showGrid}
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

		<!-- Y-axis labels -->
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

		<!-- Area fill -->
		<path d={areaPath} fill="url(#lineGradient)" />

		<!-- Line -->
		<path d={linePath} fill="none" stroke={color} stroke-width="2" />

		<!-- Data points -->
		{#if showDots}
			{#each points as point}
				<circle cx={point.x} cy={point.y} r="3" fill={color} class="hover:r-4 transition-all" />
			{/each}
		{/if}

		<!-- X-axis labels -->
		{#each labels as label, i}
			{@const x = padding.left + (i / (labels.length - 1 || 1)) * chartWidth}
			<text
				x={x}
				y={padding.top + chartHeight + 20}
				text-anchor="middle"
				class="fill-muted-foreground text-[10px]"
			>
				{label}
			</text>
		{/each}
	</svg>
</div>
