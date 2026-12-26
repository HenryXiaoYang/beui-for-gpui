// Renders every beUI sound with Chrome's Web Audio, and compares the Rust engine with it sample by
// sample: node parity/sounds.mjs   (needs parity/chrome/serve.mjs, CARGO_TARGET_DIR as for check.sh)
// Both sides draw the same random numbers, so nothing is left to chance.
import { chromium } from "playwright-core";
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const out = join(import.meta.dirname, "out/sounds");
const base = process.env.PARITY_URL ?? "http://127.0.0.1:4173";
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

const browser = await chromium.launch({ channel: "chrome" });
try {
  const page = await browser.newPage();
  page.on("pageerror", (error) => console.error(`[page] ${error.message}`));
  await page.route(`${base}/sounds-parity`, (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
  await page.goto(`${base}/sounds-parity`);
  const files = await page.evaluate(async (path) => {
    const lib = await import(path);
    // Chrome holds a parameter with a single event at its default (a filter at 350 Hz) until the
    // next block of 128 samples, so a click's start depends on where it falls in a block. The
    // recipes mean the value they set.
    const { setValueAtTime } = AudioParam.prototype;
    AudioParam.prototype.setValueAtTime = function (value, time) {
      setValueAtTime.call(this, value, 0);
      return setValueAtTime.call(this, value, time);
    };
    // The generator and seeds of crates/beui/src/sound.rs.
    const seed = (state) => {
      Math.random = () => {
        state ^= state << 13;
        state ^= state >>> 17;
        state ^= state << 5;
        return (state >>> 0) / 4294967296;
      };
    };
    // 0.035 s times 48000 is a hair over 1680, for which Chrome starts a sample later. When played,
    // the clock's own fraction decides that.
    for (const node of [OscillatorNode, AudioBufferSourceNode]) {
      const { start } = node.prototype;
      node.prototype.start = function (time, ...rest) {
        return start.call(this, Math.max(0, time - 1e-10), ...rest);
      };
    }
    const silence = lib.defineSound({ name: "", duration: 0, build() {} });
    const sounds = Object.values(lib).filter((value) => value?.render && value.name);
    const files = [];
    for (const sound of sounds) {
      for (const [take, [volume, pitch, start]] of [[1, 1, 1], [0.5, 1.25, 12345]].entries()) {
        const context = new OfflineAudioContext(2, 48000 * 2, 48000);
        const target = { context, destination: context.destination, when: 0, volume, pitch };
        seed(0x2545f491);
        lib.noiseBuffer(context);
        seed(0x9e3779b9);
        silence.render(target);
        seed(start | 1);
        sound.render(target);
        const buffer = await context.startRendering();
        const [left, right] = [buffer.getChannelData(0), buffer.getChannelData(1)];
        const samples = new Float32Array(left.length * 2);
        left.forEach((value, i) => samples.set([value, right[i]], i * 2));
        let text = "";
        const bytes = new Uint8Array(samples.buffer);
        for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
        files.push([`${sound.name}.${take}.f32`, btoa(text)]);
      }
    }
    return files;
  }, `/@fs${join(import.meta.dirname, "upstream/lib/sounds/index.ts")}`);
  for (const [name, data] of files) writeFileSync(join(out, name), Buffer.from(data, "base64"));
  console.log(`${files.length} renders from Chrome`);
} finally {
  await browser.close();
}
const { status } = spawnSync("cargo", ["test", "-q", "-p", "beui", "--no-default-features", "--features", "sounds", "--lib", "sounds_match_chrome", "--", "--ignored", "--nocapture"], { cwd: root, stdio: "inherit" });
process.exit(status ?? 1);
