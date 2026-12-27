import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const upstream = resolve(import.meta.dirname, "../../upstream");
const load = (name) => import(pathToFileURL(createRequire(join(upstream, "package.json")).resolve(name)));
const { default: tailwindcss } = await load("@tailwindcss/vite");
const { default: react } = await load("@vitejs/plugin-react");

export default {
  root: import.meta.dirname,
  cacheDir: join(upstream, "node_modules/.vite-parity"),
  plugins: [tailwindcss(), react()],
  resolve: {
    alias: [{ find: /^@\//, replacement: `${upstream}/` }],
    // Stories live outside upstream but use its packages.
    dedupe: ["react", "react-dom", "motion"],
  },
  server: { port: 4173, strictPort: true, host: "127.0.0.1", hmr: false, fs: { allow: [resolve(import.meta.dirname, "../..")] } },
  envPrefix: ["VITE_", "NEXT_PUBLIC_"],
  optimizeDeps: { entries: [join(upstream, "components/previews/**/*.preview.tsx")] },
};
