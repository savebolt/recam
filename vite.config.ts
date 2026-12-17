import { defineConfig } from "vite";
import { svelte, vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import { readFileSync } from "fs";
const pkg = JSON.parse(readFileSync("./package.json","utf8"));

export default defineConfig({
  root: "app",
  plugins: [svelte({ preprocess: vitePreprocess() })],
  define: { __APP_VERSION__: JSON.stringify(pkg.version) },
  clearScreen: false,
  server: { host: "127.0.0.1", port: 1420, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true, target: "chrome120" },
});