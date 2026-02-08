<script>
	import '../app.css';
	import Titlebar from '$lib/components/layout/Titlebar.svelte';
	import Sidebar from '$lib/components/layout/Sidebar.svelte';
	import StatusBar from '$lib/components/layout/StatusBar.svelte';
	import CommandPalette from '$lib/components/layout/CommandPalette.svelte';
	import KeyboardShortcuts from '$lib/components/layout/KeyboardShortcuts.svelte';
	import SkipLink from '$lib/components/layout/SkipLink.svelte';

	let { children } = $props();
</script>

<SkipLink />

<div class="flex h-screen flex-col overflow-hidden">
	<Titlebar />
	<div class="flex flex-1 overflow-hidden">
		<Sidebar />
		<main id="main-content" class="flex-1 overflow-y-auto bg-background p-6" tabindex="-1">
			{@render children()}
		</main>
	</div>
	<StatusBar />
	<CommandPalette />
	<KeyboardShortcuts />
</div>
