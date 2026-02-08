<script>
	import '../app.css';
	import Titlebar from '$lib/components/layout/Titlebar.svelte';
	import Sidebar from '$lib/components/layout/Sidebar.svelte';
	import StatusBar from '$lib/components/layout/StatusBar.svelte';
	import CommandPalette from '$lib/components/layout/CommandPalette.svelte';
	import KeyboardShortcuts from '$lib/components/layout/KeyboardShortcuts.svelte';

	let { children } = $props();
</script>

<div class="flex h-screen flex-col overflow-hidden">
	<Titlebar />
	<div class="flex flex-1 overflow-hidden">
		<Sidebar />
		<main class="flex-1 overflow-y-auto bg-background p-6">
			{@render children()}
		</main>
	</div>
	<StatusBar />
	<CommandPalette />
	<KeyboardShortcuts />
</div>
