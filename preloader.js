// Hourglass preloader renderer, from the Figma file "Portfolio Loading Animation"
// (frame "Reloj de arena · animación", 855 x 960, 8 s loop). All coordinates and
// timings are the frame's.
//
// It runs in a Web Worker and draws into an OffscreenCanvas, so it keeps animating
// while the page's main thread is busy starting the game. index.html starts it,
// sends it the art and forwards the loading progress. In browsers that can't hand
// a canvas to a worker, index.html runs this file on the page instead.
//
// Messages in:  { type: "init", canvas }, { type: "size", width, height },
//               { type: "art", images: { hourglass, boat, sun } } (ImageBitmaps),
//               { type: "progress", value } (0..1), { type: "finish" }
// Messages out: { type: "ready" } after the first frame, { type: "done" } after the fade-out

"use strict";

// The sand starts falling 0.5 s in, as in the Figma timeline.
const START_DELAY = 0.5;
// Fastest drain, in hourglasses per second, so a cached load still reads as falling sand.
const MAX_SPEED = 1 / 1.5;
// Fade of the upper sand, stream and drops once the hourglass is drained, in seconds.
const DRAINED_FADE = 0.2;
// Pause on the drained hourglass before fading out, in seconds.
const DRAINED_HOLD = 0.3;
// Fade-out of the whole preloader, in seconds.
const FADE_OUT = 0.6;

// The scene's sky colour (`palette::SKY`), so the hand-over to the game is seamless.
const BACKGROUND = "#2413b1";
const SAND = "#c86f83";

// Visible part of the frame (its background rectangle), fitted to the canvas.
const VIEW = { x: 18, y: 0, width: 819, height: 960 };

// Where the Figma SVG exports sit in the frame.
const ART = {
  hourglass: { x: 91.4, y: 116.1, width: 694.078, height: 753.394 },
  boat: { x: 202, y: 588, width: 244.467, height: 219.89 },
  sun: { x: 419.6, y: 145.6, width: 255.724, height: 202.43 },
};
// The boat rocks around the centre of its Figma frame.
const BOAT_PIVOT = { x: 324, y: 698 };

// Inside of the hourglass; all the sand is clipped to it.
const INTERIOR_OFFSET = { x: 106.88, y: 131.96 };
const INTERIOR = "M12.6667 691.125C131.842 692.263 250.83 694.358 370.004 696.499C402.282 697.079 434.485 697.296 466.768 697.523C482.175 697.632 498.469 697.119 513.792 697.854C520.75 698.188 528.388 699.341 535.367 700.052C559.934 702.554 585.759 706.247 610.375 707.354C618.433 707.717 627.527 707.086 635.708 706.958C634.878 700.318 631.29 692.529 629.025 686.187L616.068 649.908C609.316 631.001 602.07 610.174 593.354 592.167C590.912 587.121 587.793 581.923 585.102 576.965C582.931 572.966 580.707 568.27 578.313 564.458C570.688 552.323 560.827 539.681 551.396 528.833C543.566 519.829 535.067 511.919 526.539 503.567C520.059 497.221 513.395 490.107 506.667 484.104C483.568 463.497 458.569 445.25 433.001 427.882C419.302 418.578 406.043 409.583 391.875 400.979C379.295 393.34 366.105 386.153 353.327 378.801C348.078 375.781 339.414 369.881 334.083 367.729C331.4 366.646 324.962 365.024 323 363.771C321.188 362.613 319.289 360.308 317.458 359.021C315.519 357.657 312.012 356.446 310.333 355.063C305.226 350.853 308.328 349.766 306.771 344.375C306.414 343.139 305.46 341.604 305.188 340.417C304.486 337.361 305.776 330.29 307.562 327.75C307.764 327.463 312.258 323.671 312.708 323.396C314.608 322.237 321.365 321.212 324.124 320.095L375.078 299.45C423.871 279.68 471.665 259.929 517.901 234.609C541.085 221.913 561.134 209.371 581.996 193.072C586.057 189.899 590.687 186.63 594.542 183.271C618.446 162.437 640.232 136.674 651.938 106.875C653.541 102.792 654.786 97.3798 656.072 93.0937C661.126 76.2486 663.411 58.3086 661.491 40.7495C661.306 39.064 659.807 22.4509 659.458 22.1667C659.352 22.0804 652.242 20.4575 651.641 20.315C636.304 16.6828 621.398 14.8224 605.625 15.4375C597.59 15.751 589.174 17.309 581.083 17.8125C571.313 18.4205 560.103 17.8125 550.208 17.8125C540.05 17.8125 529.451 18.1735 519.333 17.8125C489.609 16.7509 459.494 13.6143 429.619 12.1687C370.524 9.31 311.654 6.89542 252.526 4.70567C168.445 1.59125 84.1193 1.10675 0 0C0.775833 18.6255 4.30033 37.3493 6.88908 55.8196C8.61887 68.157 9.83171 82.1125 12.2708 94.2083C19.6856 130.982 37.1719 174.536 61.3542 203.458C72.1588 216.381 86.4777 228.643 100.542 237.896C118.851 249.941 139.662 257.938 159.591 266.814C189.854 280.29 219.719 293.554 249.598 307.782L264.833 315.037C266.139 315.658 269.484 317.534 270.75 317.854C274.4 318.78 277.236 318.618 280.25 321.021C284.351 324.29 288.429 332.916 289.354 338.042C289.604 339.426 289.354 342.941 289.354 344.503C289.354 345.044 289.459 348.819 289.354 349.125C289.129 349.781 287.831 351.664 287.416 352.356C282.612 360.362 277.682 358.315 269.958 359.813C266.885 360.408 253.762 367.079 249.885 369.073C241.126 373.577 231.779 377.956 223.25 382.771C199.484 396.188 176.001 413.314 155.958 431.854C107.261 476.9 79.0796 531.438 51.1725 590.473C44.0974 605.44 37.2954 620.025 30.685 635.19C26.3475 645.14 21.8033 655.415 18.6042 665.792C16.1967 673.601 14.5667 683.019 12.6667 691.125Z";

// Sand surface: a wave 180 px long, scrolled left by one wave per loop.
const WAVE = "M0 6C30 -2 60 -2 90 6C120 14 150 14 180 6C210 -2 240 -2 270 6C300 14 330 14 360 6C390 -2 420 -2 450 6C480 14 510 14 540 6C570 -2 600 -2 630 6C660 14 690 14 720 6C750 -2 780 -2 810 6C840 14 870 14 900 6C930 -2 960 -2 990 6C1020 14 1050 14 1080 6C1110 -2 1140 -2 1170 6C1200 14 1230 14 1260 6V30H0V6Z";
const WAVE_LENGTH = 180;
const LOOP = 8;

// Falling grains: 18 drops at five x positions in three sizes, in six staggered
// groups that alternately drift 3 px left and right.
const DROP_PERIOD = 0.78;
const DROP_FALL = 0.58;
const DROP_STAGGER = 0.09;
const DROPS = Array.from({ length: 18 }, (_, i) => {
  const [width, height] = [[2, 7], [3, 8], [4, 9]][i % 3];
  const group = i % 6;
  return { x: 399 + 3 * (i % 5), width, height, group, dx: group % 2 ? 3 : -3 };
});

// Keyframes as fractions of the 8 s loop, eased with ease-in-out between keys.
const SWAY_TIMES = [0, 0.25, 0.5, 0.75, 1];
const BOAT_X = [0, 140, 0, 140, 0];
const SUN_X = [0, -110, 0, -110, 0];
const BOB_TIMES = [0, 0.0625, 0.1563, 0.2563, 0.3563, 0.4563, 0.5563, 0.6563, 0.7563, 0.875, 1];
const BOAT_Y = [0, 0, -3, 2, -4, 2, -3, 1, -1, 0, 0];
const BOAT_ROTATION = [0, 0, -1.2, 1, -1.4, 1.2, -1, 0.7, -0.4, 0, 0]; // degrees

// The stream wobbles between 8 and 11 px wide, its left edge shifting slightly.
const WOBBLE_PERIOD = 0.76;
const WOBBLE_TIMES = [0, 0.5, 1];
const WOBBLE_X = [0.5, -1, 0.5];
const WOBBLE_WIDTH = [8, 11, 8];

// CSS cubic-bezier timing function.
function bezier(x1, y1, x2, y2) {
  const at = (a, b, t) => 3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
  return (x) => {
    let lo = 0;
    let hi = 1;
    for (let i = 0; i < 20; i++) {
      const t = (lo + hi) / 2;
      if (at(x1, x2, t) < x) lo = t;
      else hi = t;
    }
    return at(y1, y2, (lo + hi) / 2);
  };
}
const easeIn = bezier(0.42, 0, 1, 1);
const easeInOut = bezier(0.42, 0, 0.58, 1);

// Value of a keyframe track at `t` (0..1).
function track(times, values, t) {
  for (let i = 1; i < times.length; i++) {
    if (t <= times[i]) {
      const u = (t - times[i - 1]) / (times[i] - times[i - 1]);
      return values[i - 1] + (values[i] - values[i - 1]) * easeInOut(u);
    }
  }
  return values[values.length - 1];
}

// 0 before `start`, 1 after `start + duration`, linear in between.
function ramp(time, start, duration) {
  return Math.min(Math.max((time - start) / duration, 0), 1);
}

function createPreloader(send) {
  const interior = new Path2D(INTERIOR);
  const wave = new Path2D(WAVE);
  const requestFrame = self.requestAnimationFrame
    ? (f) => self.requestAnimationFrame(f)
    : (f) => setTimeout(() => f(performance.now()), 1000 / 60);

  let canvas = null;
  let ctx = null;
  let images = {};
  let target = 0;
  let shown = 0;
  let finished = false;
  let drainedAt = null;
  let start = null;
  let last = null;
  let ready = false;

  function frame(now) {
    // Draw nothing until the art arrives (the page shows the background colour
    // meanwhile), and start the timeline from there.
    if (!images.hourglass) {
      requestFrame(frame);
      return;
    }
    start ??= now;
    const time = (now - start) / 1000;
    const dt = last === null ? 0 : (now - last) / 1000;
    last = now;

    if (time >= START_DELAY) {
      shown = Math.min(target, shown + MAX_SPEED * dt);
    }
    if (finished && shown >= 1 && drainedAt === null) {
      drainedAt = time;
    }
    const outro = drainedAt === null ? 0 : time - drainedAt;
    const opacity = 1 - ramp(outro, DRAINED_HOLD, FADE_OUT);

    draw(time, shown, outro, opacity);

    if (!ready) {
      ready = true;
      send({ type: "ready" });
    }
    if (opacity <= 0) {
      send({ type: "done" });
      return;
    }
    requestFrame(frame);
  }

  function draw(time, p, outro, opacity) {
    const { width, height } = canvas;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, width, height);
    ctx.globalAlpha = opacity;
    ctx.fillStyle = BACKGROUND;
    ctx.fillRect(0, 0, width, height);

    // Fit the frame's visible part to the canvas, centred.
    const scale = Math.min(width / VIEW.width, height / VIEW.height);
    ctx.setTransform(
      scale,
      0,
      0,
      scale,
      (width - VIEW.width * scale) / 2 - VIEW.x * scale,
      (height - VIEW.height * scale) / 2 - VIEW.y * scale,
    );

    const loop = (time % LOOP) / LOOP;
    image("hourglass");

    ctx.save();
    ctx.translate(track(SWAY_TIMES, BOAT_X, loop), track(BOB_TIMES, BOAT_Y, loop));
    ctx.translate(BOAT_PIVOT.x, BOAT_PIVOT.y);
    ctx.rotate((track(BOB_TIMES, BOAT_ROTATION, loop) * Math.PI) / 180);
    ctx.translate(-BOAT_PIVOT.x, -BOAT_PIVOT.y);
    image("boat");
    ctx.restore();

    ctx.save();
    ctx.translate(track(SWAY_TIMES, SUN_X, loop), 0);
    image("sun");
    ctx.restore();

    // Sand: the upper sand drains to reveal the sun, the lower sand covers the boat.
    ctx.save();
    ctx.translate(INTERIOR_OFFSET.x, INTERIOR_OFFSET.y);
    ctx.clip(interior);
    ctx.translate(-INTERIOR_OFFSET.x, -INTERIOR_OFFSET.y);
    ctx.fillStyle = SAND;

    // Upper sand, stream and drops fade out once drained.
    const flowing = 1 - ramp(outro, 0, DRAINED_FADE);
    const fall = 357 - 304 * p;

    ctx.globalAlpha = opacity * flowing;
    ctx.fillRect(95, 130 + 343 * p, 690, 344 - 343 * p);

    ctx.globalAlpha = opacity * ramp(time, 0.5, 0.15);
    ctx.fillRect(95, 827 - 304 * p, 690, 16.423 + 304 * p);

    const wobble = (time % WOBBLE_PERIOD) / WOBBLE_PERIOD;
    ctx.globalAlpha = opacity * flowing * ramp(time, 0.4, 0.1);
    ctx.beginPath();
    roundRect(402 + track(WOBBLE_TIMES, WOBBLE_X, wobble), 470, track(WOBBLE_TIMES, WOBBLE_WIDTH, wobble), fall, 4.5);
    ctx.fill();

    ctx.globalAlpha = opacity * flowing;
    ctx.beginPath();
    for (const drop of DROPS) {
      const local = time - START_DELAY - drop.group * DROP_STAGGER;
      const phase = local % DROP_PERIOD;
      if (local < 0 || phase >= DROP_FALL) continue;
      const k = easeIn(phase / DROP_FALL);
      const cx = drop.x + drop.width / 2 + drop.dx * k;
      const cy = 470 + drop.height / 2 + fall * k;
      ctx.moveTo(cx + drop.width / 2, cy);
      ctx.ellipse(cx, cy, drop.width / 2, drop.height / 2, 0, 0, 2 * Math.PI);
    }
    ctx.fill();

    const scroll = -(loop * WAVE_LENGTH);
    ctx.globalAlpha = opacity * flowing;
    surface(scroll - 100, 118 + 343 * p);
    ctx.globalAlpha = opacity * ramp(time, 0.5, 0.35);
    surface(scroll - 100, 815 - 304 * p);

    ctx.restore();
  }

  function image(name) {
    const bitmap = images[name];
    const { x, y, width, height } = ART[name];
    if (bitmap) ctx.drawImage(bitmap, x, y, width, height);
  }

  function surface(x, y) {
    ctx.save();
    ctx.translate(x, y);
    ctx.fill(wave);
    ctx.restore();
  }

  function roundRect(x, y, width, height, radius) {
    if (ctx.roundRect) ctx.roundRect(x, y, width, height, Math.min(radius, width / 2, height / 2));
    else ctx.rect(x, y, width, height);
  }

  return function receive(message) {
    switch (message.type) {
      case "init":
        canvas = message.canvas;
        ctx = canvas.getContext("2d");
        requestFrame(frame);
        break;
      case "size":
        canvas.width = message.width;
        canvas.height = message.height;
        break;
      case "art":
        for (const bitmap of Object.values(images)) bitmap.close();
        images = message.images;
        break;
      case "progress":
        target = Math.max(target, Math.min(Math.max(message.value, 0), 1));
        break;
      case "finish":
        target = 1;
        finished = true;
        break;
    }
  };
}

if (typeof WorkerGlobalScope !== "undefined" && self instanceof WorkerGlobalScope) {
  const receive = createPreloader((message) => self.postMessage(message));
  self.onmessage = (event) => receive(event.data);
} else {
  self.createPreloader = createPreloader;
}
