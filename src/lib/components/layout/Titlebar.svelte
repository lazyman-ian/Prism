<script lang="ts">
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { Icon, iconPaths } from '$lib/components/icons';
	import Badge from '$lib/components/ui/badge/badge.svelte';
	import SearchBox from '$lib/components/search/SearchBox.svelte';
	import { watcherStore } from '$lib/stores/watcher';

	// Check if running in Tauri environment
	const isTauri = typeof window !== 'undefined' && 'isTauri' in window && !!window.isTauri;
	const appWindow = isTauri ? getCurrentWindow() : null;

	let isMinimizing = $state(false);
	let isMaximizing = $state(false);
	let isClosing = $state(false);

	// Auto-start watcher on mount
	onMount(() => {
		watcherStore.start();
	});

	async function minimize() {
		if (!appWindow || isMinimizing) return;
		isMinimizing = true;
		try {
			await appWindow.minimize();
		} catch (error) {
			console.error('Failed to minimize window:', error);
		} finally {
			isMinimizing = false;
		}
	}

	async function maximize() {
		if (!appWindow || isMaximizing) return;
		isMaximizing = true;
		try {
			await appWindow.toggleMaximize();
		} catch (error) {
			console.error('Failed to toggle maximize:', error);
		} finally {
			isMaximizing = false;
		}
	}

	async function close() {
		if (!appWindow || isClosing) return;
		isClosing = true;
		try {
			await appWindow.close();
		} catch (error) {
			console.error('Failed to close window:', error);
			isClosing = false;
		}
	}
</script>

<div
	data-tauri-drag-region
	class="flex h-12 items-center justify-between bg-card border-b border-border px-4"
>
	<div class="flex items-center gap-3 select-none">
		<div class="text-lg font-semibold">Prism</div>
	</div>

	<div class="flex items-center gap-4">
		<!-- Global Search -->
		<SearchBox />

		<!-- Watcher Status -->
		<div class="flex items-center gap-2" data-tauri-drag-region="false">
			{#if $watcherStore.active}
				<Badge variant="outline" class="gap-1.5 border-prism-emerald/30 bg-prism-emerald/10 text-prism-emerald">
					<Icon size={12}>
						{#snippet children()}
							<path d={iconPaths.wifi} />
						{/snippet}
					</Icon>
					<span class="text-[10px]">Syncing</span>
				</Badge>
			{:else if $watcherStore.error}
				<Badge variant="outline" class="gap-1.5 border-destructive/30 bg-destructive/10 text-destructive" title={$watcherStore.error}>
					<Icon size={12}>
						{#snippet children()}
							<path d={iconPaths.alertCircle} />
						{/snippet}
					</Icon>
					<span class="text-[10px]">Error</span>
				</Badge>
			{:else}
				<Badge variant="outline" class="gap-1.5 border-muted/50 bg-muted/20 text-muted-foreground">
					<Icon size={12}>
						{#snippet children()}
							<path d={iconPaths.wifiOff} />
						{/snippet}
					</Icon>
					<span class="text-[10px]">Idle</span>
				</Badge>
			{/if}
		</div>

		<!-- Window Controls -->
		<div class="flex items-center gap-2">
			<button
				onclick={minimize}
				disabled={isMinimizing}
				class="flex h-8 w-8 items-center justify-center rounded-md hover:bg-accent text-muted-foreground hover:text-foreground transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
				title="Minimize"
				aria-label="Minimize window"
			>
				<svg width="12" height="12" viewBox="0 0 12 12" fill="none" xmlns="http://www.w3.org/2000/svg">
					<rect x="2" y="5" width="8" height="2" fill="currentColor" />
				</svg>
			</button>
			<button
				onclick={maximize}
				disabled={isMaximizing}
				class="flex h-8 w-8 items-center justify-center rounded-md hover:bg-accent text-muted-foreground hover:text-foreground transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
				title="Maximize"
				aria-label="Toggle maximize window"
			>
				<svg width="12" height="12" viewBox="0 0 12 12" fill="none" xmlns="http://www.w3.org/2000/svg">
					<rect x="2" y="2" width="8" height="8" stroke="currentColor" stroke-width="2" fill="none" />
				</svg>
			</button>
			<button
				onclick={close}
				disabled={isClosing}
				class="flex h-8 w-8 items-center justify-center rounded-md hover:bg-destructive text-muted-foreground hover:text-destructive-foreground transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
				title="Close"
				aria-label="Close window"
			>
				<svg width="12" height="12" viewBox="0 0 12 12" fill="none" xmlns="http://www.w3.org/2000/svg">
					<path d="M2 2L10 10M10 2L2 10" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
				</svg>
			</button>
		</div>
	</div>
</div>
