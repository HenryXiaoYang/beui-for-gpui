// Plays a scenario against beUI in Chrome: node parity/chrome/player.mjs <story> [out dir]
// The page's clock is frozen and moves in 16ms steps, the same ones the GPUI player takes.
import { chromium } from "playwright-core";
import { existsSync, mkdirSync, readFileSync, realpathSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { loadScenario, root } from "./scenario.mjs";

const STEP = 16;
const story = process.argv[2];
const scenario = loadScenario(story);
const out = process.argv[3] ?? join(root, "out", story);
const base = process.env.PARITY_URL ?? "http://127.0.0.1:4173";

// The page's own scale factor below only enlarges. The browser's makes it place boxes on device
// pixels, as on a Retina screen. The last flag takes the place of Playwright's own list, with which
// the End key does not move the caret in a text field.
const launch = () => chromium.launch({ channel: "chrome", args: ["--hide-scrollbars", "--force-color-profile=srgb", "--force-device-scale-factor=2", ...(scenario.frameLimit ? [] : ["--disable-frame-rate-limit", "--disable-gpu-vsync"]), "--disable-features=ElasticOverscroll"] });
// One browser each, which is quicker, and keeps each short: on some machines Chrome is ended from
// outside after half a minute. Then it is done again.
await Promise.all(scenario.themes.map(async (theme) => {
  for (let tries = 1; ; tries++) {
    const browser = await launch();
    try {
      await play(browser, theme);
      return;
    } catch (error) {
      if (tries === 3 || !/has been closed|crashed/.test(error.message)) throw error;
      console.error(`[retry] ${theme}: ${error.message.split("\n")[0]}`);
    } finally {
      // Closing can hang, and what is left ends with this process.
      await Promise.race([browser.close(), new Promise((done) => setTimeout(done, 3000))]);
    }
  }
}));
process.exit();

async function photo(url) {
  const folder = join(root, "photos");
  // The same rule as in crates/gallery/src/photos.rs.
  const file = join(folder, url.replace(/[^a-zA-Z0-9]/g, "_"));
  if (!existsSync(file)) {
    const response = await fetch(url, { headers: { accept: "image/jpeg,image/png,image/svg+xml" } });
    if (!response.ok) throw new Error(`${response.status} from ${url}`);
    mkdirSync(folder, { recursive: true });
    const part = `${file}.${process.pid}.part`;
    writeFileSync(part, Buffer.from(await response.arrayBuffer()));
    renameSync(part, file);
  }
  return readFileSync(file);
}

async function play(browser, theme) {
  const [width, height] = scenario.size;
  const page = await browser.newPage({
    viewport: { width, height },
    deviceScaleFactor: 2,
    reducedMotion: scenario.reducedMotion ? "reduce" : "no-preference",
    permissions: ["clipboard-read", "clipboard-write"],
    locale: "en-US",
    timezoneId: "UTC",
  });
  page.on("pageerror", (error) => console.error(`[page] ${error.message}`));
  // The browser's own frames, before the fake clock replaces this function.
  await page.addInitScript(() => {
    window.__realFrame = window.requestAnimationFrame.bind(window);
    window.__observers = { made: 0, fired: false };
    for (const kind of ["scroll", "scrollend"]) addEventListener(kind, () => (window.__scrolls = kind === "scroll"), true);
    for (const name of ["ResizeObserver", "IntersectionObserver"]) {
      const Real = window[name];
      window[name] = class extends Real {
        constructor(callback, options) {
          window.__observers.made++;
          super((...args) => {
            window.__observers.fired = true;
            callback(...args);
          }, options);
        }
      };
    }
  });
  // Installing alone would let the clock run in real time. Fake animation frames come every 16ms
  // from here, so starting a whole number of them early makes each step land on one.
  const time = new Date(scenario.time);
  await page.clock.install({ time: new Date(time.getTime() - 63 * STEP) });
  await page.clock.pauseAt(time);
  await page.addInitScript((seed) => {
    // The server shows an error in any story on the pages of all. The client leaves the element for
    // it alone if there is one of that name.
    customElements.define("vite-error-overlay", class extends HTMLElement {
      close() {}
    });
    // Browsers drop fractions of a millisecond from delays. The fake clock keeps them, and timers
    // that start each other would drift.
    for (const name of ["setTimeout", "setInterval"]) {
      const start = window[name];
      window[name] = (run, delay, ...rest) => start(run, Math.trunc(delay) || 0, ...rest);
    }
    // `motion` hands work to the browser's own animations when it can, which no fake clock
    // reaches. They are stepped by hand below, from the moment they start.
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...options) {
      const animation = animate.apply(this, options);
      const { pause, play } = animation;
      pause.call(animation);
      animation.currentTime = 0;
      const clock = (animation.__clock = { since: null, held: false });
      // Setting the real one would let the animation run on the real clock.
      Object.defineProperty(animation, "startTime", {
        get: () => clock.since,
        set: (time) => (clock.since = time),
      });
      animation.pause = () => {
        clock.held = true;
      };
      animation.play = () => {
        // One that follows the scroll position needs no clock.
        if (animation.timeline !== document.timeline) return play.call(animation);
        clock.held = false;
        clock.since = performance.now() - Number(animation.currentTime ?? 0);
      };
      return animation;
    };
    // Chrome scrolls smoothly on its own clock. This is the same scroll on the fake one, measured in
    // Chrome 159: √distance / 60 seconds, 1.5 at most, starting over when it is sent on.
    const { scrollTo, scrollIntoView } = Element.prototype;
    const glides = new Map();
    const place = (box) => [box.scrollLeft, box.scrollTop];
    const end = (box) => [box.scrollWidth - box.clientWidth, box.scrollHeight - box.clientHeight];
    const curve = (x) => {
      // cubic-bezier(0.4, 0, 0, 1)
      let [low, high] = [0, 1];
      for (let i = 0; i < 40; i++) {
        const t = (low + high) / 2;
        if (1.2 * (1 - t) ** 2 * t + t ** 3 < x) low = t;
        else high = t;
      }
      return 3 * (1 - low) * low ** 2 + low ** 3;
    };
    const put = (box, [left, top]) => scrollTo.call(box, { left, top, behavior: "instant" });
    const glide = (box, to) => {
      const from = place(box), last = end(box);
      to = to.map((to, i) => Math.max(0, Math.min(to, last[i])));
      const distance = Math.hypot(to[0] - from[0], to[1] - from[1]);
      if (!distance) return glides.delete(box);
      const now = Math.round(performance.now());
      // Asked for in a frame it starts with that one, and else with the next.
      const start = Math.ceil(now / 16) * 16;
      const ms = Math.min(Math.sqrt(distance) / 60, 1.5) * 1000;
      const own = { at: from };
      glides.set(box, own);
      const step = () => {
        if (glides.get(box) !== own) return;
        // Something else has scrolled it, and that ends this. Less content does not.
        if (place(box).some((at, i) => Math.abs(at - Math.min(own.at[i], end(box)[i])) > 1)) return glides.delete(box);
        const t = Math.max(0, (Math.round(performance.now()) - start) / ms);
        own.at = from.map((from, i) => from + (to[i] - from) * (t < 1 ? curve(t) : 1));
        put(box, own.at);
        requestAnimationFrame(t < 1 ? step : arrive);
      };
      const arrive = () => {
        if (glides.get(box) !== own) return;
        glides.delete(box);
        const page = box === document.scrollingElement;
        (page ? document : box).dispatchEvent(new Event("scrollend", { bubbles: page }));
      };
      requestAnimationFrame(step);
    };
    const go = (box, args, by) => {
      const to = typeof args[0] === "object" ? args[0] : { left: args[0], top: args[1] };
      const at = place(box), from = by ? at : [0, 0];
      const target = [to?.left, to?.top].map((to, i) => (to === undefined ? at[i] : from[i] + to));
      if (to?.behavior === "smooth") return glide(box, target);
      glides.delete(box);
      put(box, target);
    };
    Element.prototype.scrollTo = Element.prototype.scroll = function (...args) { go(this, args, false); };
    Element.prototype.scrollBy = function (...args) { go(this, args, true); };
    window.scrollTo = window.scroll = (...args) => go(document.scrollingElement, args, false);
    window.scrollBy = (...args) => go(document.scrollingElement, args, true);
    Element.prototype.scrollIntoView = function (options) {
      if (options?.behavior !== "smooth") return scrollIntoView.call(this, options);
      const boxes = [];
      for (let box = this.parentElement; box; box = box.parentElement) boxes.push([box, place(box)]);
      scrollIntoView.call(this, { ...options, behavior: "instant" });
      for (const [box, from] of boxes) {
        const to = place(box);
        if (to[0] === from[0] && to[1] === from[1]) continue;
        put(box, from);
        glide(box, to);
      }
    };
    // The browser takes every step for a scroll of its own, which ends at once.
    addEventListener("scrollend", (event) => {
      if (glides.has(event.target === document ? document.scrollingElement : event.target)) event.stopImmediatePropagation();
    }, true);
    // Same generator as beui's `random` in the GPUI player.
    let state = seed;
    window.__reseed = () => {
      state = seed;
    };
    Math.random = () => {
      state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
      return state / 4294967296;
    };
  }, 1);
  // Pictures from the web are kept in parity/photos, so that both players show the same bytes.
  const loading = new Set();
  // Through the debugging protocol, because Playwright's own routes refuse every favicon.
  const network = await page.context().newCDPSession(page);
  network.on("Fetch.requestPaused", ({ requestId, request }) => {
    const answer = (async () => {
      if (new URL(request.url).origin === new URL(base).origin) return network.send("Fetch.continueRequest", { requestId });
      const body = await photo(request.url);
      const type = body.subarray(0, 300).includes("<svg") ? [{ name: "content-type", value: "image/svg+xml" }] : [];
      await network.send("Fetch.fulfillRequest", {
        requestId,
        responseCode: 200,
        responseHeaders: [{ name: "access-control-allow-origin", value: "*" }, ...type],
        body: body.toString("base64"),
      });
    })().catch((error) => {
      // The page may be gone already.
      console.error(`[photo] ${error.message}`);
      return network.send("Fetch.failRequest", { requestId, errorReason: "Failed" }).catch(() => {});
    }).finally(() => loading.delete(answer));
    if (new URL(request.url).origin !== new URL(base).origin) loading.add(answer);
  });
  await network.send("Fetch.enable", { patterns: [{ urlPattern: "http*" }] });
  let custom = join(import.meta.dirname, "../stories", `${story}.tsx`);
  // The server keeps what it has read, so the address changes with the file.
  custom = existsSync(custom) ? `${pathToFileURL(realpathSync(custom)).pathname}?at=${Math.round(statSync(custom).mtimeMs)}` : null;
  const query = new URLSearchParams({ story, theme, ...(custom && { custom }) });
  await page.goto(`${base}/index.html?${query}`);
  await until(page, () => window.__ready?.());
  // A font only loads when some text needs it, and a story that measures text as it appears would get
  // the widths of another font.
  await page.evaluate(() => Promise.all([...document.fonts].map((font) => font.load())));

  let pointer = [0, 0];
  const settle = async (frame = false) => {
    await react(frame);
    while (loading.size) {
      await Promise.all(loading);
      await react();
    }
  };
  const react = (frame = false) => page.evaluate(async (frame) => {
    const turns = async () => {
      // React schedules work on a message channel, which stays real.
      for (let i = 0; i < 4; i++) {
        await new Promise((done) => {
          const channel = new MessageChannel();
          channel.port1.onmessage = done;
          channel.port2.postMessage(0);
        });
      }
    };
    await turns();
    const pending = [...document.images].filter((image) => {
      const box = image.getBoundingClientRect();
      const seen = box.bottom > 0 && box.right > 0 && box.top < innerHeight && box.left < innerWidth;
      return !image.complete && (seen || image.loading !== "lazy");
    });
    if (pending.length) {
      await Promise.all(pending.map((image) => new Promise((done) => {
        image.addEventListener("load", done);
        image.addEventListener("error", done);
      })));
      await turns();
    }
    // Resize and intersection observers report at the end of a real frame, after its callbacks.
    // What they change can move something else they watch.
    for (let i = 0; i < 5 && window.__observers.made; i++) {
      window.__observers.fired = false;
      await new Promise((done) => window.__realFrame(done));
      await turns();
      if (!window.__observers.fired) break;
    }
    if (frame) {
      await new Promise((done) => window.__realFrame(done));
      await turns();
    }
  }, frame);
  // CSS transitions and animations run on the browser's timeline, so they are stepped by hand, and
  // so are the browser animations that `motion` starts.
  const css = async (ms) => {
    const finished = await page.evaluate(async (ms) => {
      const seen = (window.__css ??= new WeakSet());
      let finished = 0;
      const move = (animation, time) => {
        const end = Number(animation.effect?.getComputedTiming().endTime ?? 0);
        if (time < end) {
          animation.currentTime = time;
        } else if (animation.playState !== "finished") {
          animation.finish();
          finished++;
        }
      };
      for (const animation of document.getAnimations()) {
        if (animation.__clock) {
          const clock = animation.__clock;
          if (clock.held || animation.timeline !== document.timeline) continue;
          // Unless `motion` says when it started, it does in the next frame.
          if (ms > 0) clock.since ??= performance.now();
          if (clock.since !== null) move(animation, performance.now() - clock.since);
          continue;
        }
        if (!seen.has(animation)) {
          seen.add(animation);
          // With reduced motion beUI's stylesheet makes every transition 0.01ms long. Held at its
          // start, one would hide whatever `motion` writes.
          if (Number(animation.effect?.getComputedTiming().endTime) < 1) {
            animation.finish();
            continue;
          }
          animation.pause();
          animation.currentTime = 0;
          continue;
        }
        // Every animation is paused here, so whether the stylesheet pauses it has to be asked.
        const { target, pseudoElement } = animation.effect ?? {};
        if (animation instanceof CSSAnimation && getComputedStyle(target, pseudoElement).animationPlayState.includes("paused")) continue;
        move(animation, Number(animation.currentTime ?? 0) + ms);
      }
      // Chrome draws text in moving layers depending on what it drew before, so every step is
      // drawn, however busy the machine is.
      await new Promise((done) => window.__realFrame(done));
      return finished;
    }, ms);
    // The browser tells `motion` in its next real frame.
    if (finished) await settle(true);
  };
  // A millisecond at a time, so that React answers a timer when it fires and not a frame later.
  const tick = () => page.evaluate(async (step) => {
    for (let i = 0; i < step; i++) {
      await window.__pwClock.controller.runFor(1);
      await new Promise((done) => {
        const channel = new MessageChannel();
        channel.port1.onmessage = done;
        channel.port2.postMessage(0);
      });
    }
  }, STEP);
  const wait = async (ms) => {
    for (let passed = 0; passed < ms; passed += STEP) {
      const real = performance.now();
      await tick();
      await settle();
      await css(STEP);
      // The scrolls that keys and the wheel start stay Chrome's, which must not fall behind this clock.
      if (await page.evaluate(() => window.__scrolls)) await new Promise((done) => setTimeout(done, Math.max(0, STEP - performance.now() + real)));
    }
  };
  const shoot = async (name) => {
    await css(0);
    mkdirSync(join(out, theme), { recursive: true });
    writeFileSync(join(out, theme, `${name}.chrome.png`), await page.screenshot({ animations: "allow", caret: "hide" }));
  };

  // The fake clock's origin is off by a millisecond now and then, and its frames count from there.
  const phase = Math.round(await page.evaluate(() => performance.now())) % STEP;
  await page.clock.runFor(STEP - phase);
  // Loading took some of its time. The date starts where the GPUI player's does.
  await page.clock.setSystemTime(time);
  await page.evaluate(() => {
    document.documentElement.style.overscrollBehavior = "none";
    window.__start();
  });
  await settle();
  await css(0);
  for (const step of scenario.steps) {
    const [action, value] = Object.entries(step)[0];
    switch (action) {
      case "wait": await wait(value); break;
      case "shot": await shoot(value); break;
      case "move": pointer = value; await page.mouse.move(...value); break;
      case "down": await page.mouse.down({ button: value === "right" ? "right" : "left" }); break;
      case "up": await page.mouse.up({ button: value === "right" ? "right" : "left" }); break;
      case "click": pointer = value; await page.mouse.move(...value); await page.mouse.down(); await page.mouse.up(); break;
      case "drag": {
        const { to, ms = 160 } = value;
        const from = pointer, count = Math.ceil(ms / STEP);
        for (let i = 1; i <= count; i++) {
          await page.mouse.move(...from.map((v, k) => v + ((to[k] - v) * i) / count));
          await wait(STEP);
        }
        pointer = to;
        break;
      }
      case "scroll": await page.mouse.wheel(...value); break;
      case "key": await page.keyboard.press(value); break;
      case "type": await page.keyboard.type(value); break;
      default: throw new Error(`unknown step ${action}`);
    }
    // Transitions that an event starts have to be caught now, or their first step is lost.
    if (!["wait", "shot"].includes(action)) {
      await settle();
      await css(0);
    }
  }
  await page.close();
}

// React needs a few timers to show a lazy story, and Playwright's own waiting would hang on the
// frozen clock.
async function until(page, condition) {
  for (let i = 0; i < 400; i++) {
    if (await page.evaluate(condition)) return;
    await new Promise((resolve) => setTimeout(resolve, 25));
    await page.clock.runFor(STEP);
  }
  throw new Error("the story never rendered");
}
