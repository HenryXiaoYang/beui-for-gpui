// Serves beUI's previews for the comparison: node parity/chrome/serve.mjs
import { createRequire } from "node:module";
import { join } from "node:path";

const require = createRequire(join(import.meta.dirname, "../upstream/package.json"));
const { createServer } = await import(require.resolve("vite"));
const server = await createServer({ configFile: join(import.meta.dirname, "web/vite.config.mjs") });
await server.listen();
server.printUrls();
