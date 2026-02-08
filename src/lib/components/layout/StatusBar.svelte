<script lang="ts">
	import { Icon, iconPaths } from '$lib/components/icons';

	// Mock data - will be replaced with real data from stores
	let indexStatus = $state<'fresh' | 'indexing' | 'error'>('fresh');
	let totalSessions = $state(234);
	let lastIndexed = $state('2 min ago');
</script>

<div class="flex h-7 items-center justify-between border-t border-border bg-card px-4 text-xs">
	<!-- Left: Search hint -->
	<div class="flex items-center gap-2 text-muted-foreground">
		<Icon size={14}>
			{#snippet children()}
				<path d={iconPaths.search} />
			{/snippet}
		</Icon>
		<span>
			<kbd class="rounded bg-accent px-1.5 py-0.5 font-mono text-xs">⌘K</kbd>
			Search anywhere...
		</span>
	</div>

	<!-- Right: Index status -->
	<div class="flex items-center gap-3">
		<div class="flex items-center gap-1.5">
			{#if indexStatus === 'indexing'}
				<div class="h-2 w-2 animate-pulse rounded-full bg-primary" title="Indexing..."></div>
				<span class="text-muted-foreground">Indexing...</span>
			{:else if indexStatus === 'error'}
				<div class="h-2 w-2 rounded-full bg-destructive" title="Index error"></div>
				<span class="text-destructive">Index error</span>
			{:else}
				<div class="h-2 w-2 rounded-full bg-green-500" title="Index up to date"></div>
				<span class="text-muted-foreground">
					{totalSessions} sessions • {lastIndexed}
				</span>
			{/if}
		</div>
	</div>
</div>
