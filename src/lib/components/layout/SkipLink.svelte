<script lang="ts">
	/**
	 * Skip to main content link
	 * Allows keyboard users to bypass navigation
	 */
	function skipToMain() {
		const main = document.querySelector('main');
		if (main) {
			main.tabIndex = -1;
			main.focus();
			main.scrollIntoView();
		}
	}
</script>

<a
	href="#main-content"
	class="skip-link"
	onclick={(e) => {
		e.preventDefault();
		skipToMain();
	}}
>
	Skip to main content
</a>

<style>
	.skip-link {
		position: absolute;
		left: -9999px;
		z-index: 999;
		padding: 0.5rem 1rem;
		background: #000;
		color: #fff;
		text-decoration: none;
		border-radius: 0 0 0.25rem 0;
	}

	.skip-link:focus {
		left: 0;
		top: 0;
	}
</style>
