<script lang="ts">
	import type { TokenUsage } from '$lib/types/backend';

	interface CostTimelineProps {
		tokenUsages: TokenUsage[];
	}

	let { tokenUsages }: CostTimelineProps = $props();

	interface DataPoint {
		index: number;
		model: string;
		inputTokens: number;
		outputTokens: number;
		costDelta: number;
		cumulativeCost: number;
		timestamp: number;
	}

	const dataPoints = $derived.by(() => {
		if (tokenUsages.length === 0) return [];

		const sorted = [...tokenUsages].sort((a, b) => a.message_index - b.message_index);
		let cumulative = 0;
		return sorted.map((u): DataPoint => {
			cumulative += u.cost_usd;
			return {
				index: u.message_index,
				model: u.model,
				inputTokens: u.input_tokens,
				outputTokens: u.output_tokens,
				costDelta: u.cost_usd,
				cumulativeCost: cumulative,
				timestamp: u.timestamp
			};
		});
	});

	const maxCost = $derived(dataPoints.length > 0 ? dataPoints[dataPoints.length - 1]!.cumulativeCost : 0);

	const padding = { top: 16, right: 16, bottom: 28, left: 48 };
	const width = 600;
	const height = 150;
	const chartW = width - padding.left - padding.right;
	const chartH = height - padding.top - padding.bottom;

	function xScale(i: number, total: number): number {
		if (total <= 1) return padding.left + chartW / 2;
		return padding.left + (i / (total - 1)) * chartW;
	}

	function yScale(cost: number): number {
		if (maxCost === 0) return padding.top + chartH;
		return padding.top + chartH - (cost / maxCost) * chartH;
	}

	const linePath = $derived.by(() => {
		if (dataPoints.length === 0) return '';
		const total = dataPoints.length;
		return dataPoints
			.map((p, i) => {
				const x = xScale(i, total);
				const y = yScale(p.cumulativeCost);
				return i === 0 ? `M${x},${y}` : `L${x},${y}`;
			})
			.join(' ');
	});

	const areaPath = $derived.by(() => {
		if (dataPoints.length === 0) return '';
		const total = dataPoints.length;
		const baseline = padding.top + chartH;
		const lineSegments = dataPoints
			.map((p, i) => {
				const x = xScale(i, total);
				const y = yScale(p.cumulativeCost);
				return i === 0 ? `M${x},${baseline} L${x},${y}` : `L${x},${y}`;
			})
			.join(' ');
		const lastX = xScale(total - 1, total);
		return `${lineSegments} L${lastX},${baseline} Z`;
	});

	const yTicks = $derived.by(() => {
		if (maxCost === 0) return [0];
		const count = 3;
		return Array.from({ length: count + 1 }, (_, i) => (maxCost / count) * i);
	});

	function modelColor(model: string): string {
		const lower = model.toLowerCase();
		if (lower.includes('opus')) return 'var(--color-prism-peach)';
		if (lower.includes('haiku')) return 'var(--color-prism-blue)';
		return 'var(--color-prism-purple)';
	}

	function modelTailwindClass(model: string): string {
		const lower = model.toLowerCase();
		if (lower.includes('opus')) return 'text-prism-peach';
		if (lower.includes('haiku')) return 'text-prism-blue';
		return 'text-prism-purple';
	}

	function formatCost(cost: number): string {
		if (cost < 0.01) return `$${cost.toFixed(4)}`;
		return `$${cost.toFixed(3)}`;
	}

	function formatTokens(n: number): string {
		if (n >= 1000) return `${(n / 1000).toFixed(1)}K`;
		return `${n}`;
	}

	let hoveredIndex = $state<number | null>(null);

	const hoveredPoint = $derived(hoveredIndex !== null ? dataPoints[hoveredIndex] : null);
</script>

<div class="rounded-lg border border-border bg-card">
	<div class="border-b border-border px-4 py-3">
		<h3 class="text-sm font-semibold">
			Cost Timeline
			{#if maxCost > 0}
				<span class="ml-2 text-xs font-normal text-muted-foreground">
					Total: {formatCost(maxCost)}
				</span>
			{/if}
		</h3>
	</div>

	{#if dataPoints.length === 0}
		<div class="flex h-[150px] items-center justify-center text-sm text-muted-foreground">
			No cost data available
		</div>
	{:else}
		<div class="relative px-2 py-2">
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<svg
				viewBox="0 0 {width} {height}"
				class="w-full"
				style="height: 150px"
				onmouseleave={() => (hoveredIndex = null)}
			>
				<!-- Y-axis gridlines + labels -->
				{#each yTicks as tick}
					{@const y = yScale(tick)}
					<line
						x1={padding.left}
						y1={y}
						x2={padding.left + chartW}
						y2={y}
						stroke="currentColor"
						class="text-border"
						stroke-dasharray="3,3"
						stroke-width="0.5"
					/>
					<text
						x={padding.left - 6}
						y={y + 3}
						text-anchor="end"
						class="fill-muted-foreground"
						font-size="9"
					>
						{formatCost(tick)}
					</text>
				{/each}

				<!-- X-axis labels -->
				{#if dataPoints.length > 1}
					<text
						x={padding.left}
						y={height - 4}
						text-anchor="start"
						class="fill-muted-foreground"
						font-size="9"
					>
						#1
					</text>
					<text
						x={padding.left + chartW}
						y={height - 4}
						text-anchor="end"
						class="fill-muted-foreground"
						font-size="9"
					>
						#{dataPoints.length}
					</text>
				{/if}

				<!-- Area fill -->
				<path d={areaPath} class="fill-prism-purple/10" />

				<!-- Line -->
				<path d={linePath} fill="none" class="stroke-prism-purple" stroke-width="2" />

				<!-- Data points -->
				{#each dataPoints as point, i}
					{@const x = xScale(i, dataPoints.length)}
					{@const y = yScale(point.cumulativeCost)}
					<circle
						cx={x}
						cy={y}
						r={hoveredIndex === i ? 5 : 3}
						fill={modelColor(point.model)}
						class="cursor-pointer transition-all"
						stroke="var(--color-card)"
						stroke-width="1.5"
						onmouseenter={() => (hoveredIndex = i)}
					/>
					<!-- Invisible larger hit area -->
					<circle
						cx={x}
						cy={y}
						r="12"
						fill="transparent"
						class="cursor-pointer"
						onmouseenter={() => (hoveredIndex = i)}
					/>
				{/each}

				<!-- Hover crosshair -->
				{#if hoveredIndex !== null}
					{@const x = xScale(hoveredIndex, dataPoints.length)}
					<line
						x1={x}
						y1={padding.top}
						x2={x}
						y2={padding.top + chartH}
						stroke="currentColor"
						class="text-muted-foreground/40"
						stroke-dasharray="2,2"
						stroke-width="0.5"
					/>
				{/if}
			</svg>

			<!-- Tooltip -->
			{#if hoveredPoint}
				<div
					class="pointer-events-none absolute top-0 left-1/2 z-10 -translate-x-1/2 rounded-md border border-border bg-popover px-3 py-2 text-xs shadow-md"
				>
					<div class="flex items-center gap-1.5">
						<span class="font-medium {modelTailwindClass(hoveredPoint.model)}">
							{hoveredPoint.model}
						</span>
						<span class="text-muted-foreground">msg #{hoveredPoint.index + 1}</span>
					</div>
					<div class="mt-1 grid grid-cols-2 gap-x-3 gap-y-0.5">
						<span class="text-muted-foreground">Input</span>
						<span class="text-right font-mono">{formatTokens(hoveredPoint.inputTokens)}</span>
						<span class="text-muted-foreground">Output</span>
						<span class="text-right font-mono">{formatTokens(hoveredPoint.outputTokens)}</span>
						<span class="text-muted-foreground">Delta</span>
						<span class="text-right font-mono">{formatCost(hoveredPoint.costDelta)}</span>
						<span class="text-muted-foreground">Total</span>
						<span class="text-right font-mono font-semibold">{formatCost(hoveredPoint.cumulativeCost)}</span>
					</div>
				</div>
			{/if}

			<!-- Model legend -->
			{#if dataPoints.length > 0}
				{@const models = [...new Set(dataPoints.map(p => p.model))]}
				<div class="mt-1 flex items-center justify-center gap-3 text-[10px] text-muted-foreground">
					{#each models as model}
						<div class="flex items-center gap-1">
							<span
								class="inline-block h-2 w-2 rounded-full"
								style="background-color: {modelColor(model)}"
							></span>
							<span>{model}</span>
						</div>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</div>
