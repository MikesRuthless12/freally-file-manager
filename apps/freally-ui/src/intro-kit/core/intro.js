/**
 * ⛔⛔ THE FREALLY INTRO: its engine (the owner, 2026-11-17: "i want all my apps to have the same
 * type of intro to start the app … it will be a "Freally" staple"; "each app gets it's own "VERY
 * COOL" animation"; "think of more modern ways … to up your game").
 *
 * Real-time, in WebGL2, four passes a frame:
 *   1. THE FACE: the app's icon drawn again by its scene's own fragment shader (the scene moves
 *      what is in the picture: fingers, keys, hammers, bars, glows);
 *   2. THE SPARKS: points of light the scene places, added onto the face;
 *   3. THE CAMERA: the face as a card in perspective (scale, a focus, a tilt), a light sweeping
 *      across it, its edges fading where the camera has pushed past the window;
 *   4. BLOOM: what is bright glows, out into the window's transparency.
 * Every frame is a function of the time alone, so a frame can be drawn again exactly (the demo's
 * pictures, the tests). The time is the music's own clock where there is music.
 *
 * ⛔ Synced into each app, never edited there (check-intro-kit.mjs).
 */

/** The fade on the way out, ms: the window's, as Wavelyne's splash has always had it. */
export const LEAVE_MS = 420;
/** Reduced motion: the still, this long, silent. */
export const STILL_MS = 900;
/**
 * Each app's hold, ms: its icon shows, still and silent, for as long as its old intro played,
 * then fades and the app opens (the owner, 2026-12-01: "stay there … as long as the intro was
 * before … and then go to the app"). An app takes its own value from here, never its own number.
 */
export const HOLD_MS = Object.freeze({
  'file-manager': 8020,
  'midi-master': 8127,
  sourcerer: 8127,
  wavelyne: 8409,
});
/** How long the sound's clock may stand still before the page's clock takes over, ms. */
export const STALL_MS = 500;

/**
 * ⛔ **The intro's time, ms: the sound's clock, and the page's when the sound stops.**
 * `heard()` is the time the sound has reached and `now()` the page's clock. While the sound plays,
 * the picture is on its time, sample for sample. ⚠ A sound clock that stands still for `STALL_MS`
 * (the output gone, the device taken by another application, the context suspended under it)
 * hands over to the page's clock from where it stood, so the picture never waits on silence.
 */
export function introClock({ heard, now }) {
  let last = Number.NaN;
  let lastAt = now();
  let wall = null;
  return () => {
    const at = now();
    if (wall !== null) return wall.from + (at - wall.at);
    const ms = heard();
    if (ms !== last) {
      last = ms;
      lastAt = at;
      return ms;
    }
    if (at - lastAt >= STALL_MS) {
      wall = { from: Math.max(0, ms), at };
      return wall.from;
    }
    return ms;
  };
}

/**
 * The face pass: the picture's own coordinates, y down from its top. ⚠ Its top row is written at
 * the framebuffer's top (the texture's t = 1); the card reads it so.
 */
const VERTEX_FACE = `#version 300 es
in vec2 aPos;
out vec2 vUv;
void main() {
  vUv = vec2(aPos.x * 0.5 + 0.5, 0.5 - aPos.y * 0.5);
  gl_Position = vec4(aPos, 0.0, 1.0);
}`;

/** Texture to texture (bloom, the last pass): the framebuffer's own coordinates, nothing flipped. */
const VERTEX_FULL = `#version 300 es
in vec2 aPos;
out vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}`;

/** The camera: the face's grid (face pixels) carried to the window in perspective. */
const VERTEX_CARD = `#version 300 es
in vec2 aPos;
uniform vec2 uFace;
uniform vec2 uFocus;
uniform float uScale;
uniform float uTilt;
uniform float uFocal;
uniform vec2 uCanvas;
uniform vec2 uShift;
out vec2 vUv;
out vec2 vScreen;
void main() {
  vec2 face = aPos * uFace;
  vec2 v = (face - uFocus) * uScale;
  float y = v.y * cos(uTilt);
  float z = v.y * sin(uTilt);
  float k = uFocal / (uFocal + z);
  vec2 screen = uCanvas * 0.5 + uShift + vec2(v.x, y) * k;
  vScreen = screen;
  vUv = aPos;
  gl_Position = vec4(screen.x / uCanvas.x * 2.0 - 1.0, 1.0 - screen.y / uCanvas.y * 2.0, 0.0, 1.0);
}`;

const FRAGMENT_CARD = `#version 300 es
precision highp float;
in vec2 vUv;
in vec2 vScreen;
uniform sampler2D uFaceTex;
uniform vec2 uCanvas;
uniform float uOpacity;
uniform float uSweep;
uniform float uEdge;
out vec4 outColor;
void main() {
  // ⚠ The face's top row is at the top of its framebuffer (t = 1).
  vec4 c = texture(uFaceTex, vec2(vUv.x, 1.0 - vUv.y));
  // the light sweeping across: a soft diagonal band, only where the picture is
  float band = vUv.x * 0.8 + vUv.y * 0.6 - uSweep;
  float sweep = exp(-band * band * 90.0) * step(-1.0, uSweep);
  c.rgb += vec3(1.0, 1.0, 0.92) * sweep * 0.55 * c.a;
  // the window's edge: where the camera has pushed past it, the picture fades out
  vec2 e = min(vScreen, uCanvas - vScreen);
  float edge = mix(1.0, smoothstep(0.0, uEdge, min(e.x, e.y)), step(0.5, uEdge));
  outColor = c * uOpacity * edge;
}`;

const FRAGMENT_BRIGHT = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform float uThreshold;
out vec4 outColor;
void main() {
  vec4 c = texture(uTex, vUv);
  float l = max(c.r, max(c.g, c.b));
  float k = smoothstep(uThreshold, uThreshold + 0.25, l);
  outColor = vec4(c.rgb * k, c.a * k);
}`;

const FRAGMENT_BLUR = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform vec2 uStep;
out vec4 outColor;
void main() {
  vec4 s = texture(uTex, vUv) * 0.2270270270;
  s += (texture(uTex, vUv + uStep * 1.3846153846) + texture(uTex, vUv - uStep * 1.3846153846)) * 0.3162162162;
  s += (texture(uTex, vUv + uStep * 3.2307692308) + texture(uTex, vUv - uStep * 3.2307692308)) * 0.0702702703;
  outColor = s;
}`;

const FRAGMENT_COMBINE = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uBase;
uniform sampler2D uBloomA;
uniform sampler2D uBloomB;
uniform sampler2D uBloomC;
uniform float uBloom;
out vec4 outColor;
void main() {
  vec4 base = texture(uBase, vUv);
  vec4 glow = (texture(uBloomA, vUv) * 0.35 + texture(uBloomB, vUv) * 0.5 + texture(uBloomC, vUv) * 0.6) * uBloom;
  // premultiplied: light added where the picture is not makes its own alpha
  vec3 rgb = base.rgb + glow.rgb;
  float a = clamp(max(base.a, max(rgb.r, max(rgb.g, rgb.b)) * 0.9), 0.0, 1.0);
  outColor = vec4(min(rgb, vec3(a)), a);
}`;

const VERTEX_SPARK = `#version 300 es
in vec4 aSpark;
in vec4 aColor;
uniform vec2 uFace;
out vec4 vColor;
void main() {
  vColor = aColor;
  gl_PointSize = aSpark.z;
  gl_Position = vec4(aSpark.x / uFace.x * 2.0 - 1.0, 1.0 - aSpark.y / uFace.y * 2.0, 0.0, 1.0);
}`;

const FRAGMENT_SPARK = `#version 300 es
precision highp float;
in vec4 vColor;
out vec4 outColor;
void main() {
  vec2 d = gl_PointCoord - 0.5;
  float r = length(d) * 2.0;
  float core = exp(-r * r * 9.0);
  float halo = exp(-r * r * 2.5) * 0.35;
  float a = (core + halo) * vColor.a;
  outColor = vec4(vColor.rgb * a, a);
}`;

function compile(gl, type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
    const why = gl.getShaderInfoLog(shader);
    gl.deleteShader(shader);
    throw new Error(`the intro's shader did not compile: ${why}`);
  }
  return shader;
}

function program(gl, vertex, fragment) {
  const made = gl.createProgram();
  gl.attachShader(made, compile(gl, gl.VERTEX_SHADER, vertex));
  gl.attachShader(made, compile(gl, gl.FRAGMENT_SHADER, fragment));
  gl.linkProgram(made);
  if (!gl.getProgramParameter(made, gl.LINK_STATUS)) {
    throw new Error(`the intro's program did not link: ${gl.getProgramInfoLog(made)}`);
  }
  const uniforms = new Map();
  const count = gl.getProgramParameter(made, gl.ACTIVE_UNIFORMS);
  for (let at = 0; at < count; at += 1) {
    const info = gl.getActiveUniform(made, at);
    const name = info.name.replace(/\[0\]$/, '');
    uniforms.set(name, { location: gl.getUniformLocation(made, info.name), type: info.type, size: info.size });
  }
  return { program: made, uniforms };
}

function target(gl, width, height, mipmaps = false) {
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, mipmaps ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const framebuffer = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  return { texture, framebuffer, width, height, mipmaps };
}

/** Sets a program's uniforms from a plain object (numbers, arrays, nested arrays flattened). */
function setUniforms(gl, made, values) {
  for (const [name, value] of Object.entries(values)) {
    const slot = made.uniforms.get(name);
    if (slot === undefined) continue;
    const flat = Array.isArray(value) ? value.flat(2) : [value];
    switch (slot.type) {
      case gl.FLOAT:
        gl.uniform1fv(slot.location, flat);
        break;
      case gl.FLOAT_VEC2:
        gl.uniform2fv(slot.location, flat);
        break;
      case gl.FLOAT_VEC3:
        gl.uniform3fv(slot.location, flat);
        break;
      case gl.FLOAT_VEC4:
        gl.uniform4fv(slot.location, flat);
        break;
      case gl.INT:
      case gl.SAMPLER_2D:
        gl.uniform1iv(slot.location, flat.map((each) => Math.round(each)));
        break;
      default:
        break;
    }
  }
}

/** The picture, loaded and decoded. */
export function loadImage(url) {
  return new Promise((done, fail) => {
    const image = new Image();
    image.decoding = 'async';
    image.onload = () => image.decode().then(() => done(image), () => done(image));
    image.onerror = () => fail(new Error(`the intro's picture did not load: ${url}`));
    image.src = url;
  });
}

/**
 * ⛔⛔ THE INTRO, ON A CANVAS. `scene` is the app's (its face shader, its timeline, its size);
 * `image` its icon. Answers `{ duration, draw(ms), play({ audio }), still(), destroy() }`.
 * `draw(ms)` paints the frame at that time; `play` runs it on the music's clock (or the page's,
 * without music) and resolves when the scene has finished, before the fade.
 */
export function createIntro(canvas, scene, image, { pixelRatio = globalThis.devicePixelRatio ?? 1 } = {}) {
  const gl = canvas.getContext('webgl2', {
    alpha: true,
    premultipliedAlpha: true,
    antialias: true,
    preserveDrawingBuffer: true,
  });
  if (gl === null) throw new Error('no WebGL2 here');
  const css = scene.canvas;
  const ratio = Math.min(2, Math.max(1, pixelRatio));
  canvas.width = Math.round(css * ratio);
  canvas.height = Math.round(css * ratio);
  const W = canvas.width;
  const H = canvas.height;
  const face = scene.face;

  const quad = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quad);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);

  // the card's grid, so the perspective maps the picture without bending it
  const N = 40;
  const grid = [];
  for (let y = 0; y < N; y += 1) {
    for (let x = 0; x < N; x += 1) {
      const a = [x / N, y / N];
      const b = [(x + 1) / N, y / N];
      const c = [x / N, (y + 1) / N];
      const d = [(x + 1) / N, (y + 1) / N];
      grid.push(...a, ...b, ...c, ...b, ...d, ...c);
    }
  }
  const card = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, card);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(grid), gl.STATIC_DRAW);
  const sparkBuffer = gl.createBuffer();

  const icon = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, icon);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);

  const faceProgram = program(gl, VERTEX_FACE, scene.shader);
  const cardProgram = program(gl, VERTEX_CARD, FRAGMENT_CARD);
  const brightProgram = program(gl, VERTEX_FULL, FRAGMENT_BRIGHT);
  const blurProgram = program(gl, VERTEX_FULL, FRAGMENT_BLUR);
  const combineProgram = program(gl, VERTEX_FULL, FRAGMENT_COMBINE);
  const sparkProgram = program(gl, VERTEX_SPARK, FRAGMENT_SPARK);

  const faceTarget = target(gl, face, face, true);
  const sceneTarget = target(gl, W, H);
  const halfA = target(gl, W >> 1, H >> 1);
  const halfB = target(gl, W >> 1, H >> 1);
  const quarterA = target(gl, W >> 2, H >> 2);
  const quarterB = target(gl, W >> 2, H >> 2);
  const eighthA = target(gl, W >> 3, H >> 3);
  const eighthB = target(gl, W >> 3, H >> 3);

  const full = (made) => {
    gl.useProgram(made.program);
    const at = gl.getAttribLocation(made.program, 'aPos');
    gl.bindBuffer(gl.ARRAY_BUFFER, quad);
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  const into = (made, out) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, out?.framebuffer ?? null);
    gl.viewport(0, 0, out?.width ?? W, out?.height ?? H);
  };
  const bind = (unit, texture) => {
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, texture);
  };

  function draw(ms) {
    const frame = scene.frame(Math.max(0, Math.min(ms, scene.duration)));
    gl.disable(gl.DEPTH_TEST);

    // 1. the face
    into(faceProgram, faceTarget);
    gl.disable(gl.BLEND);
    gl.useProgram(faceProgram.program);
    bind(0, icon);
    setUniforms(gl, faceProgram, { uImage: 0, uSize: [face, face], ...frame.face });
    full(faceProgram);

    // 2. the sparks, added
    const sparks = frame.sparks ?? [];
    if (sparks.length > 0) {
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(sparkProgram.program);
      setUniforms(gl, sparkProgram, { uFace: [face, face] });
      const data = new Float32Array(sparks.length * 8);
      sparks.forEach((spark, at) => {
        data.set([spark.x, spark.y, spark.size * (face / 1254), 0, ...spark.color, spark.alpha], at * 8);
      });
      gl.bindBuffer(gl.ARRAY_BUFFER, sparkBuffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      const position = gl.getAttribLocation(sparkProgram.program, 'aSpark');
      const colour = gl.getAttribLocation(sparkProgram.program, 'aColor');
      gl.enableVertexAttribArray(position);
      gl.vertexAttribPointer(position, 4, gl.FLOAT, false, 32, 0);
      gl.enableVertexAttribArray(colour);
      gl.vertexAttribPointer(colour, 4, gl.FLOAT, false, 32, 16);
      gl.drawArrays(gl.POINTS, 0, sparks.length);
      gl.disableVertexAttribArray(colour);
    }
    gl.bindTexture(gl.TEXTURE_2D, faceTarget.texture);
    gl.generateMipmap(gl.TEXTURE_2D);

    // 3. the camera
    into(cardProgram, sceneTarget);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(cardProgram.program);
    bind(0, faceTarget.texture);
    const camera = frame.camera;
    setUniforms(gl, cardProgram, {
      uFaceTex: 0,
      uFace: [face, face],
      uFocus: [camera.focus[0] * face, camera.focus[1] * face],
      uScale: (camera.scale * scene.fit * W) / face,
      uTilt: camera.tilt ?? 0,
      uFocal: 2.2 * W,
      uCanvas: [W, H],
      uShift: [(camera.shift?.[0] ?? 0) * W, (camera.shift?.[1] ?? 0) * H],
      uOpacity: camera.opacity ?? 1,
      uSweep: frame.sweep ?? -9,
      uEdge: camera.edge ? camera.edge * W : 0,
    });
    const at = gl.getAttribLocation(cardProgram.program, 'aPos');
    gl.bindBuffer(gl.ARRAY_BUFFER, card);
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0);
    gl.drawArrays(gl.TRIANGLES, 0, grid.length / 2);

    // 4. bloom
    gl.disable(gl.BLEND);
    into(brightProgram, halfA);
    gl.useProgram(brightProgram.program);
    bind(0, sceneTarget.texture);
    setUniforms(gl, brightProgram, { uTex: 0, uThreshold: frame.bloomThreshold ?? 0.55 });
    full(brightProgram);
    gl.useProgram(blurProgram.program);
    const blur = (from, to, dx, dy, size) => {
      into(blurProgram, to);
      bind(0, from.texture);
      setUniforms(gl, blurProgram, { uTex: 0, uStep: [dx / size[0], dy / size[1]] });
      full(blurProgram);
    };
    // ⚠ Small, even steps at each level: wide steps print copies of a bright shape beside it
    // (found 2026-11-17: a second F beside the F), not a glow.
    blur(halfA, halfB, 1, 0, [halfA.width, halfA.height]);
    blur(halfB, halfA, 0, 1, [halfA.width, halfA.height]);
    blur(halfA, quarterA, 1, 0, [halfA.width, halfA.height]);
    blur(quarterA, quarterB, 0, 1, [quarterA.width, quarterA.height]);
    blur(quarterB, quarterA, 1, 0, [quarterA.width, quarterA.height]);
    blur(quarterA, quarterB, 0, 1, [quarterA.width, quarterA.height]);
    blur(quarterB, eighthA, 1, 0, [quarterA.width, quarterA.height]);
    blur(eighthA, eighthB, 0, 1, [eighthA.width, eighthA.height]);
    blur(eighthB, eighthA, 1, 0, [eighthA.width, eighthA.height]);
    blur(eighthA, eighthB, 0, 1, [eighthA.width, eighthA.height]);
    into(combineProgram, null);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(combineProgram.program);
    bind(0, sceneTarget.texture);
    bind(1, halfA.texture);
    bind(2, quarterB.texture);
    bind(3, eighthB.texture);
    setUniforms(gl, combineProgram, {
      uBase: 0,
      uBloomA: 1,
      uBloomB: 2,
      uBloomC: 3,
      uBloom: frame.bloom ?? 0.4,
    });
    full(combineProgram);
  }

  let raf = 0;
  let stopped = false;
  // The play under way: its promise's end and its sound, so destroy() ends
  // both (Gemini's review, B-5: destroyed mid-play, the promise never
  // ended and the sound played on).
  let ending = null;
  let sound = null;

  /**
   * Runs it. `audio`: an AudioBuffer to play from its first sample, or none. ⚠ Only on a context
   * that is running: a suspended one would hold the sound back and start it out of time, so the
   * intro plays silent on the page's clock instead.
   */
  function play({ audio = null, context = null } = {}) {
    return new Promise((resolve) => {
      const done = () => {
        ending = null;
        resolve();
      };
      if (stopped) return done();
      ending = done;
      const now = () => performance.now();
      let clock;
      if (audio !== null && context !== null && context.state === 'running') {
        const source = context.createBufferSource();
        sound = source;
        source.buffer = audio;
        source.connect(context.destination);
        const start = context.currentTime + 0.05;
        source.start(start);
        clock = introClock({ heard: () => (context.currentTime - start) * 1000, now });
      } else {
        const start = now();
        clock = () => now() - start;
      }
      const tick = () => {
        if (stopped) return done();
        const ms = clock();
        draw(Math.max(0, ms));
        if (ms >= scene.duration) return done();
        raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
    });
  }

  return {
    duration: scene.duration,
    draw,
    play,
    still: () => draw(scene.still ?? 0),
    destroy() {
      stopped = true;
      cancelAnimationFrame(raf);
      if (sound !== null) {
        try {
          sound.stop();
          sound.disconnect();
        } catch {
          // already stopped, or never started
        }
        sound = null;
      }
      ending?.();
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
}
