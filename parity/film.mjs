// Films our port and beUI side by side: node parity/film.mjs [component]...   (all without names)
//
// A recipe, parity/clips/<component>.json, says what happens. Both players play it on the frozen
// clock and take a picture every 32ms, so left and right always show the same moment. What comes
// out is parity/film/media/<category>/<component>.webp, a still of it, and a .json with how far the
// two sides are apart, measured before anything is compressed. parity/film/sheets/<component>.png
// shows eight moments of it at once.
//
// A recipe has the steps of a scenario (docs/CONTRIBUTING.md) without "shot", and these:
//   { "skip": 600 }    lets time pass without filming it
//   { "slow": 4 }      plays what follows four times slower and says so, until { "slow": 1 }
//   { "still": true }  takes the picture for the page here
// "move", "click" and "drag" take the pointer there visibly. "crop": [x, y, width, height] cuts out
// a part of the stage.
import { chromium } from "playwright-core";
import { execFile, execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);
const here = import.meta.dirname;
const film = join(here, "film");
const STEP = 16, FRAME = 32;
// Pixels per CSS pixel, for sharp screens. Clips that get too big have one.
const DENSITY = 2;
const LIMIT = { clip: 500_000, still: 24_000, width: 640, height: 520, ms: [1500, 6000] };
const { units } = JSON.parse(readFileSync(join(here, "../docs/catalog.json"), "utf8"));

const names = process.argv.slice(2);
const unknown = names.filter((name) => !units.some((unit) => unit.slug === name));
if (unknown.length) throw new Error(`no component ${unknown}`);
const wanted = units.filter((unit) => !names.length || names.includes(unit.slug));

execFileSync("cargo", ["build", "-q", "-p", "beui-gallery"], { cwd: join(here, ".."), stdio: "inherit" });
const gallery = join(process.env.CARGO_TARGET_DIR ?? join(here, "../target"), "debug/beui-gallery");
// Pictures of other people's brands are not ours to show.
mkdirSync(join(film, "photos"), { recursive: true });
if (existsSync(join(here, "photos"))) cpSync(join(here, "photos"), join(film, "photos"), { recursive: true, force: false });
cpSync(join(here, "neutral"), join(film, "photos"), { recursive: true });

let failed = 0;
const queue = [...wanted];
await Promise.all(Array.from({ length: Number(process.env.JOBS ?? 3) }, async () => {
  for (let unit; (unit = queue.shift()); ) {
    try {
      console.log(await make(unit));
    } catch (error) {
      failed++;
      console.log(`${unit.slug.padEnd(24)} FAILED: ${error.message.split("\n").slice(0, 3).join(" | ")}`);
    }
  }
}));
process.exit(failed ? 1 : 0);

async function make(unit) {
  const file = join(here, "clips", `${unit.slug}.json`);
  if (!existsSync(file)) throw new Error("no recipe");
  const recipe = JSON.parse(readFileSync(file, "utf8"));
  const story = recipe.story ?? unit.stories[0].key;
  if (!unit.stories.some(({ key }) => key === story)) throw new Error(`${story} is not a story of it`);
  const { steps, frames } = plan(recipe);
  const ms = frames.reduce((sum, frame) => sum + frame.ms, 0);
  if (ms < LIMIT.ms[0] || ms > LIMIT.ms[1]) throw new Error(`lasts ${ms}ms, not ${LIMIT.ms.join(" to ")}`);

  const work = join(film, "work", unit.slug);
  rmSync(work, { recursive: true, force: true });
  mkdirSync(join(work, "scenarios", story, ".."), { recursive: true });
  symlinkSync(join(film, "photos"), join(work, "photos"));
  const { size = [640, 480], time, reducedMotion, frameLimit } = recipe;
  writeFileSync(join(work, "scenarios", `${story}.json`), JSON.stringify({ size, time, reducedMotion, frameLimit, themes: ["light"], steps }));
  const env = { ...process.env, PARITY_ROOT: work };
  const options = { env, maxBuffer: 1 << 26 };
  await Promise.all([run("node", [join(here, "chrome/player.mjs"), story], options), run(gallery, ["play", story], options)]);
  const { stdout } = await run(gallery, ["compare", story], options);

  const out = join(work, "out", story, "light");
  const pictures = (side) => frames.map(({ name }) => {
    const picture = join(out, `${name}.${side}.png`);
    if (!existsSync(picture)) throw new Error(`${side} has no picture ${name}`);
    return readFileSync(picture);
  });
  const ours = pictures("gpui"), theirs = pictures("chrome");
  if (new Set(ours.map(hash)).size < 4 || new Set(theirs.map(hash)).size < 4) throw new Error("nothing moves");
  const apart = stdout.split("\n").flatMap((line) => {
    const [, name, mean] = line.match(/^light\/(\d+)\s+([\d.]+)/) ?? [];
    return name ? [{ name, mean: Number(mean) }] : [];
  });
  if (apart.length !== frames.length) throw new Error(`${apart.length} of ${frames.length} pictures compared`);

  const composed = await compose(join(work, "composed"), recipe, size, frames, ours, theirs);
  const folder = join(film, "media", unit.category);
  mkdirSync(folder, { recursive: true });
  const clip = join(folder, `${unit.slug}.webp`), still = join(folder, `${unit.slug}.still.webp`);
  const at = frames.findIndex((frame) => frame.still);
  const shown = composed.find(({ last }) => last >= (at < 0 ? Math.floor(frames.length * 0.6) : at));
  const { width } = LIMIT;
  const encodeStill = (width) => (quality) => run("cwebp", ["-quiet", "-m", "6", "-q", quality, "-resize", String(width), "0", shown.file, "-o", still]);
  await squeeze(still, LIMIT.still, [80, 70, 60], encodeStill(width * DENSITY)).catch(() => squeeze(still, LIMIT.still, [80, 70, 60, 50, 40], encodeStill(width)));

  // Lossy frames leave traces of those before them, most of all in soft shadows, so what comes out is
  // looked at. The first that is small and clean enough wins.
  const clean = (quality) => `-near_lossless ${quality} -lossless`, lossy = (quality) => `-lossy -q ${quality}`;
  // Every picture by itself, for clips in which everything moves.
  const whole = (quality) => `-kmax 0 -lossy -q ${quality}`;
  const half = composed.map(({ file, ms }) => ({ file: file.replace(".png", ".half.png"), ms }));
  const thin = half.flatMap(({ file, ms }, i) => (i % 2 ? [] : [{ file, ms: ms + (half[i + 1]?.ms ?? 0) }]));
  let quality, wrong;
  for (const [name, pictures, options] of [
    ["sharp", composed, [clean(60), clean(40)]],
    ["half size", half, [clean(60), clean(40), lossy(95), lossy(90)]],
    ["half size, half as many", thin, [clean(60), clean(40), clean(20), lossy(95), lossy(90), lossy(85), ...[85, 75, 65].map(whole)]],
  ]) {
    if (pictures === half) await Promise.all(composed.map(({ file }, i) => run("ffmpeg", ["-loglevel", "error", "-y", "-i", file, "-vf", "scale=iw/2:-1:flags=lanczos", half[i].file])));
    for (const option of options) {
      await run("img2webp", ["-loop", "0", "-min_size", ...option.split(" "), "-m", "4", ...pictures.flatMap(({ file, ms }) => ["-d", ms, file]), "-o", clip]);
      if (statSync(clip).size > LIMIT.clip) continue;
      // Nothing is left over in whole pictures.
      wrong = option.startsWith("-kmax 0") ? 0 : await residue(clip, pictures.at(-1).file);
      if (wrong <= 0.02) quality = `${name}, ${option.replace(/^-| -lossless/g, "")}`;
      if (quality) break;
    }
    if (quality) break;
  }
  if (!quality) throw new Error(`not small and clean at once, traces ${wrong === undefined ? "unknown" : `${(wrong * 100).toFixed(1)}%`}: crop or shorten`);
  mkdirSync(join(film, "sheets"), { recursive: true });
  const every = Math.max(1, Math.floor(composed.length / 8));
  await run("ffmpeg", ["-loglevel", "error", "-y", "-i", join(work, "composed/%04d.png"), "-vf", `select=not(mod(n\\,${every})),tile=2x4:padding=8`, "-frames:v", "1", join(film, "sheets", `${unit.slug}.png`)]);

  const means = apart.map(({ mean }) => mean).sort((a, b) => a - b);
  const facts = { story, ms, frames: frames.length, median: means[means.length >> 1], worst: means.at(-1), bytes: statSync(clip).size, still: statSync(still).size };
  writeFileSync(join(folder, `${unit.slug}.json`), `${JSON.stringify(facts)}\n`);
  if (!process.env.KEEP) rmSync(work, { recursive: true, force: true });
  return `${unit.slug.padEnd(24)} ${(ms / 1000).toFixed(1)}s  ${Math.round(facts.bytes / 1000)} KB (${quality}), still ${Math.round(facts.still / 1000)} KB  traces ${(wrong * 100).toFixed(1)}%  apart ${facts.median} (worst ${facts.worst})`;
}

function hash(bytes) {
  return createHash("sha1").update(bytes).digest("hex");
}

// Tries less quality until the file is small enough.
async function squeeze(file, limit, qualities, encode) {
  for (const quality of qualities) {
    await encode(String(quality));
    if (statSync(file).size <= limit) return quality;
  }
  throw new Error(`${Math.round(statSync(file).size / 1000)} KB at the lowest quality, ${limit / 1000} allowed: crop, shorten, or use a smaller size`);
}

// The steps for the players, with a picture for every frame, and what each frame shows.
function plan({ steps: recipe, pointer = [-30, -30] }) {
  const steps = [], frames = [];
  let slow = 1, since = 0, down = false, still = false, keys = null;
  const shoot = () => {
    const name = String(frames.length).padStart(4, "0");
    steps.push({ shot: name });
    frames.push({ name, ms: since * slow, pointer, down, slow, still, keys: keys?.text });
    if (keys && (keys.left -= since * slow) <= 0) keys = null;
    since = 0;
    still = false;
  };
  const pass = (ms) => {
    for (let passed = 0; passed < ms; passed += STEP) {
      steps.push({ wait: STEP });
      since += STEP;
      if (since >= (slow > 1 ? STEP : FRAME)) shoot();
    }
  };
  const travel = (to, ms) => {
    const from = pointer, count = Math.ceil(ms / STEP);
    for (let i = 1; i <= count; i++) {
      const t = i / count, eased = t * t * (3 - 2 * t);
      pointer = from.map((at, k) => Math.round((at + (to[k] - at) * eased) * 10) / 10);
      steps.push({ move: pointer });
      pass(STEP);
    }
  };
  const glide = (to) => {
    const distance = Math.hypot(to[0] - pointer[0], to[1] - pointer[1]);
    if (distance > 1) travel(to, Math.min(560, 160 + distance));
  };
  for (const step of recipe) {
    const [action, value] = Object.entries(step)[0];
    switch (action) {
      case "skip": steps.push({ wait: value }); break;
      case "slow": slow = value; break;
      case "still": still = true; break;
      case "wait": pass(value); break;
      case "move": glide(value); break;
      case "click":
        glide(value);
        steps.push({ down: true });
        down = true;
        pass(80);
        steps.push({ up: true });
        down = false;
        break;
      case "down": steps.push(step); down = true; break;
      case "up": steps.push(step); down = false; break;
      case "drag": travel(value.to, value.ms ?? 400); break;
      case "scroll": {
        const [x, y] = value, count = Math.max(1, Math.round(Math.hypot(x, y) / 24));
        for (let i = 0; i < count; i++) {
          steps.push({ scroll: [x / count, y / count] });
          pass(STEP);
        }
        break;
      }
      case "key":
        keys = { text: value, left: 560 };
        steps.push(step);
        break;
      case "type":
        for (const character of value) {
          steps.push({ type: character });
          pass(48);
        }
        break;
      default: throw new Error(`unknown step ${action}`);
    }
  }
  return { steps, frames };
}

// The share of pixels of the clip's last frame that are visibly off, as Chrome shows it.
async function residue(clip, last) {
  const browser = await chromium.launch({ channel: "chrome" });
  const page = await browser.newPage();
  // The decoder is there on a secure page only.
  await page.goto(process.env.PARITY_URL ?? "http://127.0.0.1:4173");
  const share = await page.evaluate(async ([clip, last]) => {
    const bytes = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
    const decoder = new ImageDecoder({ data: bytes(clip), type: "image/webp" });
    await decoder.tracks.ready;
    await decoder.completed;
    const { image } = await decoder.decode({ frameIndex: decoder.tracks.selectedTrack.frameCount - 1 });
    const pixels = (source) => {
      const c = new OffscreenCanvas(image.displayWidth, image.displayHeight).getContext("2d");
      c.drawImage(source, 0, 0);
      return c.getImageData(0, 0, image.displayWidth, image.displayHeight).data;
    };
    const shown = pixels(image), filmed = pixels(await createImageBitmap(new Blob([bytes(last)])));
    let off = 0;
    for (let i = 0; i < shown.length; i += 4) off += [0, 1, 2].some((k) => Math.abs(shown[i + k] - filmed[i + k]) > 10);
    return off / (shown.length / 4);
  }, [clip, last].map((file) => readFileSync(file).toString("base64")));
  await browser.close();
  return share;
}

// Draws each pair of pictures as one, and leaves out what repeats.
async function compose(folder, { crop }, size, frames, ours, theirs) {
  // One each, because on some machines Chrome is ended from outside after half a minute.
  const browser = await chromium.launch({ channel: "chrome" });
  const page = await browser.newPage();
  const [x, y, w, h] = crop ?? [0, 0, ...size];
  const side = (LIMIT.width - 12) / 2, scale = Math.min(1, side / w), top = 26;
  const height = Math.ceil(h * scale) + top;
  if (height > LIMIT.height) throw new Error(`${height}px high, ${LIMIT.height} allowed`);
  await page.setContent(`<canvas width="${LIMIT.width * DENSITY}" height="${height * DENSITY}"></canvas>`);
  mkdirSync(folder, { recursive: true });
  const composed = [];
  let before;
  for (const [i, frame] of frames.entries()) {
    const data = await page.evaluate(async ({ frame, pair, x, y, w, h, side, scale, top, density }) => {
      const canvas = document.querySelector("canvas"), c = canvas.getContext("2d");
      c.setTransform(density, 0, 0, density, 0, 0);
      c.fillStyle = "#fff";
      c.fillRect(0, 0, canvas.width, canvas.height);
      c.imageSmoothingQuality = "high";
      const [width, height] = [w * scale, h * scale];
      for (const [i, source] of pair.entries()) {
        const image = new Image();
        image.src = `data:image/png;base64,${source}`;
        await image.decode();
        const left = i * (side + 12), at = left + (side - width) / 2;
        c.save();
        c.beginPath();
        c.roundRect(left, top, side, height, 8);
        c.clip();
        c.fillStyle = "#fcfcfc";
        c.fillRect(left, top, side, height);
        c.drawImage(image, x * 2, y * 2, w * 2, h * 2, at, top, width, height);
        const [px, py] = [at + (frame.pointer[0] - x) * scale, top + (frame.pointer[1] - y) * scale];
        if (frame.down) {
          c.fillStyle = "rgb(59 130 246 / 0.3)";
          c.beginPath();
          c.arc(px, py, 11, 0, 7);
          c.fill();
        }
        c.translate(px, py);
        c.fillStyle = "#000";
        c.fill(new Path2D("M0 0 0 13 3.2 10.2 5.4 15.2 7.6 14.2 5.4 9.4 9.6 9.4Z"));
        c.lineWidth = 1;
        c.strokeStyle = "#fff";
        c.stroke(new Path2D("M0 0 0 13 3.2 10.2 5.4 15.2 7.6 14.2 5.4 9.4 9.6 9.4Z"));
        c.restore();
        c.strokeStyle = "#e4e4e7";
        c.beginPath();
        c.roundRect(left + 0.5, top + 0.5, side - 1, height - 1, 8);
        c.stroke();
        c.font = "600 12px system-ui";
        c.fillStyle = "#3f3f46";
        c.textAlign = "left";
        c.fillText(["This library", "beUI in Chrome"][i], left + 2, 16);
        c.textAlign = "right";
        c.font = "500 11px system-ui";
        c.fillStyle = "#71717a";
        const note = [frame.slow > 1 && `${frame.slow}× slower`, frame.keys].filter(Boolean).join("   ");
        c.fillText(note, left + side - 2, 16);
      }
      return canvas.toDataURL("image/png").slice(22);
    }, { frame, pair: [ours[i], theirs[i]].map((bytes) => bytes.toString("base64")), x, y, w, h, side, scale, top, density: DENSITY });
    if (data === before) {
      composed.at(-1).ms += frame.ms;
      composed.at(-1).last = i;
      continue;
    }
    before = data;
    const file = join(folder, `${String(composed.length).padStart(4, "0")}.png`);
    writeFileSync(file, Buffer.from(data, "base64"));
    composed.push({ file, ms: frame.ms, last: i });
  }
  await browser.close();
  return composed;
}
