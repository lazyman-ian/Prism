<script lang="ts">
	/**
	 * Active Filter Chips - Dismissible chips showing active filters
	 */
	import { Icon } from '$lib/components/icons';

	interface FilterChipsProps {
		selectedProject: string | null;
		selectedBranch: string | null;
		selectedDateRange: string | null;
		selectedDuration: string | null;
		onClearProject?: () => void;
		onClearBranch?: () => void;
		onClearDateRange?: () => void;
		onClearDuration?: () => void;
		onClearAll?: () => void;
	}

	let {
		selectedProject,
		selectedBranch,
		selectedDateRange,
		selectedDuration,
		onClearProject,
		onClearBranch,
		onClearDateRange,
		onClearDuration,
		onClearAll
	}: FilterChipsProps = $props();

	// Check if any filters are active
	let hasFilters = $derived(
		!!selectedProject || !!selectedBranch || !!selectedDateRange || !!selectedDuration
	);

	// Format date range label
	function formatDateRange(value: string): string {
		const labels: Record<string, string> = {
			today: 'Today',
			week: 'Last 7 Days',
			month: 'Last 30 Days',
			quarter: 'Last 90 Days'
		};
		return labels[value] || value;
	}

	// Format duration label
	function formatDuration(value: string): string {
		const labels: Record<string, string> = {
			short: '< 30 min',
			medium: '30 min - 1 hour',
			long: '1 - 2 hours',
			'very-long': '> 2 hours'
		};
		return labels[value] || value;
	}
</script>

{#if hasFilters}
	<div class="flex flex-wrap items-center gap-2">
		<span class="text-sm text-muted-foreground">Active filters:</span>

		{#if selectedProject}
			<button
				onclick={onClearProject}
				class="flex h-6 items-center gap-1 rounded-md border border-border bg-muted/50 px-2 text-xs transition-colors hover:bg-muted"
			>
				<span>Project: {selectedProject}</span>
				<Icon size={12}>
					{#snippet children()}
						<path d="M18 6L6 18M6 6l12 12" />
					{/snippet}
				</Icon>
			</button>
		{/if}

		{#if selectedBranch}
			<button
				onclick={onClearBranch}
				class="flex h-6 items-center gap-1 rounded-md border border-border bg-muted/50 px-2 text-xs transition-colors hover:bg-muted"
			>
				<span>Branch: {selectedBranch}</span>
				<Icon size={12}>
					{#snippet children()}
						<path d="M18 6L6 18M6 6l12 12" />
					{/snippet}
				</Icon>
			</button>
		{/if}

		{#if selectedDateRange}
			<button
				onclick={onClearDateRange}
				class="flex h-6 items-center gap-1 rounded-md border border-border bg-muted/50 px-2 text-xs transition-colors hover:bg-muted"
			>
				<span>{formatDateRange(selectedDateRange)}</span>
				<Icon size={12}>
					{#snippet children()}
						<path d="M18 6L6 18M6 6l12 12" />
					{/snippet}
				</Icon>
			</button>
		{/if}

		{#if selectedDuration}
			<button
				onclick={onClearDuration}
				class="flex h-6 items-center gap-1 rounded-md border border-border bg-muted/50 px-2 text-xs transition-colors hover:bg-muted"
			>
				<span>Duration: {formatDuration(selectedDuration)}</span>
				<Icon size={12}>
					{#snippet children()}
						<path d="M18 6L6 18M6 6l12 12" />
					{/snippet}
				</Icon>
			</button>
		{/if}

		<button
			onclick={onClearAll}
			class="ml-2 text-xs text-primary hover:underline"
		>
			Clear all
		</button>
	</div>
{/if}
