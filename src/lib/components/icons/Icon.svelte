<script lang="ts">
	/**
	 * Base Icon component for consistent Lucide-style icons
	 * All icons are 24x24 grid with 2px stroke
	 */
	interface IconProps {
		size?: number;
		class?: string;
		children?: import('svelte').Snippet;
	}

	let { size = 20, class: className = '', children }: IconProps = $props();
</script>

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
	{@render children?.()}
</svg>
