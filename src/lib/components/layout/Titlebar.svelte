<script lang="ts">
	import { getCurrentWindow } from '@tauri-apps/api/window';

	const appWindow = getCurrentWindow();

	let isMinimizing = $state(false);
	let isMaximizing = $state(false);
	let isClosing = $state(false);

	async function minimize() {
		if (isMinimizing) return;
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
		if (isMaximizing) return;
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
		if (isClosing) return;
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
		<div class="text-lg font-semibold">Claude Session Manager</div>
	</div>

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
