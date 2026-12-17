import { defineConfig } from 'vite'
import wasm from "vite-plugin-wasm";


// https://vite.dev/config/
export default defineConfig({
  base: './',
  devtools: {
    // Remove this `apply` property to enable devtools for build as well
    apply: 'serve',
  },
  plugins: [wasm()],
})
