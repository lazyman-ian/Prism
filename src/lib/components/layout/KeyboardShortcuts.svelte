<script lang="ts">
	/**
	 * Global keyboard shortcuts
	 * - Cmd+1-8: Navigate to pages
	 * - Cmd+K: Open command palette (handled in CommandPalette)
	 */
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { keyboardManager } from '$lib/utils/keyboard';

	// Page shortcuts mapping
	const pageShortcuts = [
		{ key: '1', path: '/', name: 'Dashboard' },
		{ key: '2', path: '/sessions', name: 'Sessions' },
		{ key: '3', path: '/tasks', name: 'Tasks' },
		{ key: '4', path: '/plans', name: 'Plans' },
		{ key: '5', path: '/analytics', name: 'Analytics' },
		{ key: '6', path: '/monitor', name: 'Monitor' },
		{ key: '7', path: '/insights', name: 'Insights' },
		{ key: '8', path: '/settings', name: 'Settings' }
	];

	onMount(() => {
		// Register page shortcuts
		pageShortcuts.forEach(({ key, path }) => {
			keyboardManager.register({
				key,
				meta: true, // Cmd on Mac, Win on Windows
				handler: () => goto(path),
				description: `Navigate to ${path}`
			});
		});

		// Initialize keyboard manager
		const cleanup = keyboardManager.init();

		return () => {
			cleanup();
			keyboardManager.clear();
		};
	});
</script>
