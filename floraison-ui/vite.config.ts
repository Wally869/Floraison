import { defineConfig } from 'vitest/config';
import devtoolsJson from 'vite-plugin-devtools-json';
import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(), devtoolsJson()],
	server: {
		fs: {
			// Allow serving files from the WASM directory
			allow: ['..']
		}
	},
	optimizeDeps: {
		exclude: ['$lib/wasm/floraison.js']
	},
	worker: {
		format: 'es',
		plugins: () => []
	},
	test: {
		environment: 'node',
		include: ['src/**/*.spec.ts'],
		expect: { requireAssertions: true }
	}
});
