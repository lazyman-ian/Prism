<script lang="ts">
	interface DataPoint {
		label: string;
		value: number;
		color?: string;
	}

	interface Props {
		data: DataPoint[];
		title?: string;
		size?: number;
		showLegend?: boolean;
	}

	let { data, title = '', size = 200, showLegend = true }: Props = $props();

	// Default colors
	const defaultColors = [
		'rgb(71, 150, 227)', // prism-blue
		'rgb(16, 163, 127)', // prism-emerald
		'rgb(222, 115, 86)', // prism-peach
		'rgb(145, 119, 199)', // prism-purple
		'rgb(236, 72, 153)', // pink-500
		'rgb(234, 179, 8)', // yellow-500
		'rgb(20, 184, 166)', // teal-500
		'rgb(239, 68, 68)' // red-500
	];

	// Calculate total and percentages
	const total = $derived(data.reduce((sum, d) => sum + d.value, 0));
	const dataWithAngles = $derived(
		data.map((d, i) => ({
			...d,
			color: d.color || defaultColors[i % defaultColors.length] || defaultColors[0],
			percentage: total > 0 ? (d.value / total) * 100 : 0
		}))
	);

	// Calculate pie slices
	const slices = $derived(() => {
		let currentAngle = -90; // Start at top
		return dataWithAngles.map((d) => {
			const angle = (d.value / total) * 360;
			const startAngle = currentAngle;
			const endAngle = currentAngle + angle;
			currentAngle = endAngle;

			// Convert to radians
			const startRad = (startAngle * Math.PI) / 180;
			const endRad = (endAngle * Math.PI) / 180;

			// Calculate path
			const radius = size / 2 - 10;
			const centerX = size / 2;
			const centerY = size / 2;

			const x1 = centerX + radius * Math.cos(startRad);
			const y1 = centerY + radius * Math.sin(startRad);
			const x2 = centerX + radius * Math.cos(endRad);
			const y2 = centerY + radius * Math.sin(endRad);

			const largeArc = angle > 180 ? 1 : 0;

			const path =
				angle === 360
					? // Full circle
						`M ${centerX} ${centerY - radius} A ${radius} ${radius} 0 1 1 ${centerX} ${centerY + radius} A ${radius} ${radius} 0 1 1 ${centerX} ${centerY - radius}`
					: // Partial slice
						`M ${centerX} ${centerY} L ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2} Z`;

			return {
				...d,
				path,
				startAngle,
				endAngle
			};
		});
	});

	// Format percentage
	function formatPercent(pct: number): string {
		return pct.toFixed(1) + '%';
	}
</script>

<div class="flex flex-col items-center gap-4">
	{#if title}
		<h3 class="text-sm font-medium">{title}</h3>
	{/if}

	<div class="flex items-center gap-8">
		<!-- Pie Chart -->
		<svg width={size} height={size} class="overflow-visible">
			{#each slices() as slice}
				<path
					d={slice.path}
					fill={slice.color}
					class="hover:opacity-80 transition-all cursor-pointer"
				>
					<title>{slice.label}: {slice.value} ({formatPercent(slice.percentage)})</title>
				</path>
			{/each}
		</svg>

		<!-- Legend -->
		{#if showLegend}
			<div class="flex flex-col gap-2">
				{#each dataWithAngles as item}
					<div class="flex items-center gap-2 text-sm">
						<div class="h-3 w-3 rounded-sm" style="background-color: {item.color}"></div>
						<span class="text-muted-foreground">
							{item.label}: <span class="font-medium text-foreground"
								>{formatPercent(item.percentage)}</span
							>
						</span>
					</div>
				{/each}
			</div>
		{/if}
	</div>
</div>
