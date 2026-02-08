<script lang="ts">
	import { onMount } from 'svelte';
	import { commandPaletteStore, type CommandItem } from '$lib/stores/commandPalette';
	import * as Command from '$lib/components/ui/command';
	import { Search, FileText, CheckSquare, FileCode, Home } from '@lucide/svelte';

	let open = $state(false);
	let query = $state('');
	let results = $state<CommandItem[]>([]);
	let selectedIndex = $state(0);
	let loading = $state(false);

	// Subscribe to store changes
	$effect(() => {
		const unsubscribe = commandPaletteStore.subscribe(state => {
			query = state.query;
			results = state.results;
			selectedIndex = state.selectedIndex;
			loading = state.loading;
			open = state.open;
		});

		return unsubscribe;
	});

	// Watch query changes and update store
	$effect(() => {
		if (query !== undefined) {
			commandPaletteStore.setQuery(query);
		}
	});

	// Watch open changes and update store
	$effect(() => {
		if (open) {
			commandPaletteStore.open();
		} else if (open === false && commandPaletteStore) {
			commandPaletteStore.close();
		}
	});

	// Handle keyboard shortcuts
	onMount(() => {
		function handleKeydown(e: KeyboardEvent) {
			// Cmd+K / Ctrl+K to open
			if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
				e.preventDefault();
				commandPaletteStore.open();
			}
		}

		window.addEventListener('keydown', handleKeydown);
		return () => window.removeEventListener('keydown', handleKeydown);
	});

	function handleSelect(item: CommandItem) {
		commandPaletteStore.execute(item.id);
	}

	function getIcon(type: string) {
		switch (type) {
			case 'session':
				return FileText;
			case 'task':
				return CheckSquare;
			case 'plan':
				return FileCode;
			case 'action':
				return Home;
			default:
				return Search;
		}
	}

	function getTypeLabel(type: string): string {
		switch (type) {
			case 'session':
				return 'Session';
			case 'task':
				return 'Task';
			case 'plan':
				return 'Plan';
			case 'action':
				return 'Navigation';
			default:
				return '';
		}
	}

	function formatTimestamp(timestamp?: number): string {
		if (!timestamp) return '';
		const date = new Date(timestamp);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffMins = Math.floor(diffMs / 60000);
		const diffHours = Math.floor(diffMs / 3600000);
		const diffDays = Math.floor(diffMs / 86400000);

		if (diffMins < 60) return `${diffMins}m ago`;
		if (diffHours < 24) return `${diffHours}h ago`;
		if (diffDays < 7) return `${diffDays}d ago`;
		return date.toLocaleDateString();
	}
</script>

<Command.Dialog bind:open>
	<Command.Input placeholder="Search sessions, tasks, plans..." bind:value={query} />

	<Command.List>
		{#if loading}
			<Command.Loading>Searching...</Command.Loading>
		{:else if results.length === 0}
			<Command.Empty>No results found.</Command.Empty>
		{:else}
			<!-- Group by type -->
			{#each ['action', 'session', 'task', 'plan'] as type}
				{@const itemsOfType = results.filter(r => r.type === type)}
				{#if itemsOfType.length > 0}
					<Command.Group heading={getTypeLabel(type)}>
						{#each itemsOfType as item}
							{@const Icon = getIcon(item.type)}
							<Command.Item
								value={item.id}
								onselect={() => handleSelect(item)}
								data-selected={selectedIndex === results.indexOf(item)}
							>
								<Icon class="mr-2 h-4 w-4" />
								<div class="flex flex-col flex-1 min-w-0">
									<div class="font-medium truncate">{item.title}</div>
									{#if item.subtitle}
										<div class="text-sm text-zinc-500 truncate">{item.subtitle}</div>
									{/if}
								</div>
								{#if item.timestamp}
									<div class="text-xs text-zinc-400 ml-2">
										{formatTimestamp(item.timestamp)}
									</div>
								{/if}
							</Command.Item>
						{/each}
					</Command.Group>
				{/if}
			{/each}
		{/if}
	</Command.List>
</Command.Dialog>

<style>
	:global([data-selected='true']) {
		background-color: rgb(39 39 42 / 0.8);
	}
</style>
