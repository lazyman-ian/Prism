<script lang="ts">
	import { Icon, iconPaths } from '$lib/components/icons';

	interface Activity {
		id: number;
		action: string;
		target: string;
		time: string;
		type: 'session' | 'task' | 'plan' | 'index' | 'error';
	}

	interface RecentActivityProps {
		activities: Activity[];
	}

	let { activities }: RecentActivityProps = $props();

	const activityIcons = {
		session: 'messageSquare',
		task: 'checkSquare',
		plan: 'fileText',
		index: 'activity',
		error: 'alertCircle'
	} as const;

	const activityColors = {
		session: 'bg-[hsl(160,84%,39%)]/10 text-[hsl(160,84%,39%)]',
		task: 'bg-[hsl(200,70%,50%)]/10 text-[hsl(200,70%,50%)]',
		plan: 'bg-[hsl(38,92%,50%)]/10 text-[hsl(38,92%,50%)]',
		index: 'bg-[hsl(280,65%,60%)]/10 text-[hsl(280,65%,60%)]',
		error: 'bg-destructive/10 text-destructive'
	};
</script>

<div class="flex flex-col gap-3">
	{#each activities as item}
		{@const iconName = activityIcons[item.type]}
		<div class="flex items-start gap-3">
			<!-- Type Icon -->
			<div class="mt-0.5 rounded-full p-1 {activityColors[item.type]}">
				<Icon size={10}>
					{#snippet children()}
						<path d={iconPaths[iconName]} />
					{/snippet}
				</Icon>
			</div>

			<!-- Content -->
			<div class="flex-1 overflow-hidden">
				<p class="truncate text-xs font-medium text-foreground">{item.action}</p>
				<p class="truncate text-[10px] text-muted-foreground">{item.target}</p>
			</div>

			<!-- Timestamp -->
			<div class="flex items-center gap-1">
				<Icon size={10} class="text-muted-foreground">
					{#snippet children()}
						<path d={iconPaths.clock} />
					{/snippet}
				</Icon>
				<span class="whitespace-nowrap text-[10px] text-muted-foreground">{item.time}</span>
			</div>
		</div>
	{/each}
</div>
