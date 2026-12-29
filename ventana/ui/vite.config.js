import { defineConfig } from "vite";

export default defineConfig({
  // Sin nada incrustado como datos: la CSP no lo admite.
  build: { assetsInlineLimit: 0, modulePreload: { polyfill: false } },
});
