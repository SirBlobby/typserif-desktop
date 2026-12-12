import { defineConfig } from "vite";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { compileBeforeStyles } from "./scripts/compile-before-styles.ts";
import { excalidrawAssets } from "./scripts/excalidraw-assets.ts";

const host = process.env.TAURI_DEV_HOST;

const svelteKitOptions = {
  preprocess: vitePreprocess(),
  adapter: adapter({
    fallback: "index.html",
  }),
};

export default defineConfig(async () => ({
  plugins: [compileBeforeStyles(), tailwindcss(), sveltekit(svelteKitOptions), excalidrawAssets("static")],

  optimizeDeps: {
    rolldownOptions: {
      transform: {
        target: "esnext",
      },
    },
  },
  build: {
    target: "esnext",
  },

  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
