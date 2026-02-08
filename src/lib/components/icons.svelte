<script lang="ts">
	interface IconProps {
		size?: number;
		class?: string;
	}

	let { size = 20, class: className = '' }: IconProps = $props();
</script>

<!-- Lucide Icons as Svelte Components -->

<!-- LayoutDashboard -->
<svg
	xmlns="http://www.w3.org/2000/svg"
	width={size}
	height={size}
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="2"
	stroke-linecap="round"
	stroke-linejoin="round"
	class={className}
	aria-hidden="true"
>
	<rect width="7" height="9" x="3" y="3" rx="1" />
	<rect width="7" height="5" x="14" y="3" rx="1" />
	<rect width="7" height="9" x="14" y="12" rx="1" />
	<rect width="7" height="5" x="3" y="16" rx="1" />
</svg>
