<script lang="ts">
	import { page } from '$app/stores';
	import { Icon, iconPaths } from '$lib/components/icons';

	const navGroups = [
		{
			label: 'Core',
			items: [
				{ label: 'Dashboard', path: '/', icon: 'layoutDashboard' as const, shortcut: '⌘1' },
				{ label: 'Sessions', path: '/sessions', icon: 'messageSquare' as const, shortcut: '⌘2' },
				{ label: 'Tasks', path: '/tasks', icon: 'checkSquare' as const, shortcut: '⌘3' },
				{ label: 'Plans', path: '/plans', icon: 'fileText' as const, shortcut: '⌘4' }
			]
		},
		{
			label: 'Analytics',
			items: [
				{ label: 'Analytics', path: '/analytics', icon: 'barChart3' as const, shortcut: '⌘5' },
				{ label: 'Monitor', path: '/monitor', icon: 'activity' as const, shortcut: '⌘6' },
				{ label: 'Insights', path: '/insights', icon: 'lightbulb' as const, shortcut: '⌘7' }
			]
		},
		{
			label: 'System',
			items: [
				{ label: 'Settings', path: '/settings', icon: 'settings' as const, shortcut: '⌘8' }
			]
		}
	] as const;

	let isOpen = $state(true);
	let currentPath = $derived($page.url.pathname);

	function toggle() {
		isOpen = !isOpen;
	}
</script>

<aside
	class="flex flex-col border-r border-border bg-card transition-[width] duration-300 ease-in-out"
	style:width={isOpen ? '240px' : '64px'}
>
	<!-- Header with toggle -->
	<div class="flex h-12 items-center justify-between border-b border-border px-3">
		{#if isOpen}
			<Icon size={20} class="text-muted-foreground">
				{#snippet children()}
					<path d={iconPaths.menu} />
				{/snippet}
			</Icon>
		{/if}
		<button
			onclick={toggle}
			class="flex h-8 w-8 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
			title={isOpen ? 'Collapse sidebar (⌘\\)' : 'Expand sidebar (⌘\\)'}
			aria-label={isOpen ? 'Collapse sidebar' : 'Expand sidebar'}
			aria-expanded={isOpen}
		>
			<div class="transition-transform duration-300" style:transform={isOpen ? 'rotate(0deg)' : 'rotate(180deg)'}>
				<Icon size={16}>
					{#snippet children()}
						<path d={iconPaths.chevronLeft} />
					{/snippet}
				</Icon>
			</div>
		</button>
	</div>

	<!-- Navigation -->
	<nav class="flex-1 overflow-y-auto p-2" aria-label="Main navigation">
		{#each navGroups as group}
			<div class="mb-4">
				{#if isOpen}
					<div class="mb-1 px-3 text-[10px] font-semibold uppercase tracking-widest text-muted-foreground">
						{group.label}
					</div>
				{/if}
				<ul class="space-y-0.5">
					{#each group.items as item}
						{@const isActive = currentPath === item.path}
						<li>
							<a
								href={item.path}
								class="group relative flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors
									{isActive
									? 'bg-prism-purple/10 text-prism-purple'
									: 'text-muted-foreground hover:bg-accent hover:text-foreground'}"
								aria-label={item.label}
								aria-current={isActive ? 'page' : undefined}
								title={isOpen ? undefined : `${item.label} (${item.shortcut})`}
							>
								<Icon size={20} class={isActive ? 'text-prism-purple' : 'text-muted-foreground group-hover:text-foreground'}>
									{#snippet children()}
										<path d={iconPaths[item.icon]} />
									{/snippet}
								</Icon>
								{#if isOpen}
									<span class="flex-1 truncate">{item.label}</span>
									<span class="text-xs text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100">
										{item.shortcut}
									</span>
								{/if}
							</a>
						</li>
					{/each}
				</ul>
			</div>
		{/each}
	</nav>

	<!-- Footer -->
	<div class="border-t border-border p-3">
		{#if isOpen}
			<div class="text-xs text-muted-foreground">
				<div class="font-medium">v0.1.0</div>
				<div class="mt-1">234 sessions indexed</div>
			</div>
		{:else}
			<div class="text-center text-xs font-medium text-muted-foreground" title="Version 0.1.0">
				v0.1
			</div>
		{/if}
	</div>
</aside>
