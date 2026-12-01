// Home-page hero: an "agent mesh" rendered with Three.js (bundled to
// static/js/hero.js). A geodesic core stands for the governed catalog; orbiting
// nodes (one per provider, read from the catalog at build time) route packets
// into it. Skipped entirely under prefers-reduced-motion or without WebGL, in
// which case the Higgsfield key visual underneath stays as the hero.
import {
  AdditiveBlending,
  BufferAttribute,
  BufferGeometry,
  Color,
  DodecahedronGeometry,
  EdgesGeometry,
  FogExp2,
  Group,
  IcosahedronGeometry,
  LineBasicMaterial,
  LineSegments,
  PerspectiveCamera,
  Points,
  Quaternion,
  Scene,
  ShaderMaterial,
  Vector3,
  WebGLRenderer,
} from "three";

const CYAN = new Color("#22d3ee");
const VIOLET = new Color("#8b5cf6");
const WHITE = new Color("#e0f7ff");

const canvas = document.getElementById("hero-canvas");
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

function glowMaterial(opacity = 1) {
  return new ShaderMaterial({
    uniforms: {
      uPixelRatio: { value: Math.min(window.devicePixelRatio || 1, 2) },
      uOpacity: { value: opacity },
    },
    vertexShader: /* glsl */ `
      attribute float aSize;
      attribute vec3 aColor;
      uniform float uPixelRatio;
      varying vec3 vColor;
      void main() {
        vColor = aColor;
        vec4 mv = modelViewMatrix * vec4(position, 1.0);
        gl_PointSize = aSize * uPixelRatio * (40.0 / -mv.z);
        gl_Position = projectionMatrix * mv;
      }`,
    fragmentShader: /* glsl */ `
      uniform float uOpacity;
      varying vec3 vColor;
      void main() {
        float d = length(gl_PointCoord - 0.5);
        float halo = smoothstep(0.5, 0.0, d);
        float core = smoothstep(0.16, 0.0, d);
        float a = (halo * halo * 0.85 + core) * uOpacity;
        if (a < 0.01) discard;
        gl_FragColor = vec4(vColor * (0.65 + core), a);
      }`,
    transparent: true,
    depthWrite: false,
    blending: AdditiveBlending,
  });
}

function pointCloud(positions, colors, sizes, opacity) {
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(positions, 3));
  g.setAttribute("aColor", new BufferAttribute(colors, 3));
  g.setAttribute("aSize", new BufferAttribute(sizes, 1));
  return new Points(g, glowMaterial(opacity));
}

function gradientLines(geometry, opacity) {
  const pos = geometry.getAttribute("position");
  const colors = new Float32Array(pos.count * 3);
  const c = new Color();
  for (let i = 0; i < pos.count; i++) {
    c.copy(CYAN).lerp(VIOLET, (pos.getY(i) + 1.6) / 3.2);
    c.toArray(colors, i * 3);
  }
  geometry.setAttribute("color", new BufferAttribute(colors, 3));
  return new LineSegments(
    geometry,
    new LineBasicMaterial({ vertexColors: true, transparent: true, opacity, blending: AdditiveBlending, depthWrite: false }),
  );
}

// Seeded PRNG so the composition is identical on every load.
function mulberry32(seed) {
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function start() {
  let renderer;
  try {
    renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "low-power" });
  } catch {
    return; // No WebGL: keep the static key visual.
  }
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setClearColor(0x000000, 0);

  const rand = mulberry32(0x5eed);
  const scene = new Scene();
  scene.fog = new FogExp2(0x05070d, 0.045);
  const camera = new PerspectiveCamera(42, 1, 0.1, 100);
  camera.position.set(0, 0, 9);

  const rig = new Group();
  scene.add(rig);

  // Core: geodesic shell (lines + glowing vertices) and a counter-rotating inner solid.
  const shellGeo = new IcosahedronGeometry(1.6, 2);
  const shell = gradientLines(new EdgesGeometry(shellGeo, 1), 0.7);
  rig.add(shell);

  const verts = shellGeo.getAttribute("position");
  const seen = new Map();
  for (let i = 0; i < verts.count; i++) {
    const key = `${verts.getX(i).toFixed(3)},${verts.getY(i).toFixed(3)},${verts.getZ(i).toFixed(3)}`;
    if (!seen.has(key)) seen.set(key, new Vector3(verts.getX(i), verts.getY(i), verts.getZ(i)));
  }
  const coreVerts = [...seen.values()];
  {
    const p = new Float32Array(coreVerts.length * 3);
    const c = new Float32Array(coreVerts.length * 3);
    const s = new Float32Array(coreVerts.length);
    const col = new Color();
    coreVerts.forEach((v, i) => {
      v.toArray(p, i * 3);
      col.copy(CYAN).lerp(VIOLET, (v.y + 1.6) / 3.2).toArray(c, i * 3);
      s[i] = 2.2 + rand() * 1.6;
    });
    shell.add(pointCloud(p, c, s, 1));
  }
  const inner = gradientLines(new EdgesGeometry(new DodecahedronGeometry(0.85, 0)), 0.35);
  rig.add(inner);

  // Orbits: one node per provider on three tilted rings.
  const providers = Math.max(6, Math.min(Number.parseInt(canvas.dataset.providers, 10) || 46, 120));
  const rings = [
    { r: 2.7, tilt: [0.35, 0, 0.2], speed: 0.12 },
    { r: 3.3, tilt: [-0.5, 0.3, -0.35], speed: -0.08 },
    { r: 3.9, tilt: [1.15, -0.2, 0.5], speed: 0.06 },
  ];
  const orbitNodes = [];
  for (let i = 0; i < providers; i++) {
    const ring = rings[i % rings.length];
    orbitNodes.push({ ring, phase: rand() * Math.PI * 2, jitter: (rand() - 0.5) * 0.18 });
  }
  const orbitPos = new Float32Array(providers * 3);
  const orbitCol = new Float32Array(providers * 3);
  const orbitSize = new Float32Array(providers);
  orbitNodes.forEach((n, i) => {
    (rand() > 0.5 ? CYAN : VIOLET).toArray(orbitCol, i * 3);
    orbitSize[i] = 4.2 + rand() * 2.8;
  });
  const orbitPoints = pointCloud(orbitPos, orbitCol, orbitSize, 1);
  rig.add(orbitPoints);

  // Faint ring guides.
  rings.forEach((ring) => {
    const seg = 160;
    const pts = new Float32Array(seg * 2 * 3);
    for (let i = 0; i < seg; i++) {
      const a0 = (i / seg) * Math.PI * 2;
      const a1 = ((i + 1) / seg) * Math.PI * 2;
      pts.set([Math.cos(a0) * ring.r, 0, Math.sin(a0) * ring.r, Math.cos(a1) * ring.r, 0, Math.sin(a1) * ring.r], i * 6);
    }
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(pts, 3));
    const line = gradientLines(g, 0.28);
    line.rotation.set(...ring.tilt);
    ring.quat = new Quaternion().setFromEuler(line.rotation);
    rig.add(line);
  });

  // Routing links + packets: each orbit node links to its nearest core vertex.
  const linkPos = new Float32Array(providers * 2 * 3);
  const linkGeo = new BufferGeometry();
  linkGeo.setAttribute("position", new BufferAttribute(linkPos, 3));
  const links = gradientLines(linkGeo, 0.22);
  rig.add(links);

  const packetCount = Math.round(providers * 0.6);
  const packets = Array.from({ length: packetCount }, () => ({ node: Math.floor(rand() * providers), t: rand(), v: 0.25 + rand() * 0.35 }));
  const packetPos = new Float32Array(packetCount * 3);
  const packetCol = new Float32Array(packetCount * 3);
  const packetSize = new Float32Array(packetCount).fill(3);
  for (let i = 0; i < packetCount; i++) WHITE.toArray(packetCol, i * 3);
  const packetPoints = pointCloud(packetPos, packetCol, packetSize, 0.95);
  rig.add(packetPoints);

  // Deep field of dust.
  let dust;
  {
    const n = 1400;
    const p = new Float32Array(n * 3);
    const c = new Float32Array(n * 3);
    const s = new Float32Array(n);
    const col = new Color();
    for (let i = 0; i < n; i++) {
      const r = 8 + rand() * 26;
      const th = rand() * Math.PI * 2;
      const ph = Math.acos(2 * rand() - 1);
      p.set([r * Math.sin(ph) * Math.cos(th), r * Math.cos(ph) * 0.6, r * Math.sin(ph) * Math.sin(th) - 6], i * 3);
      col.copy(CYAN).lerp(VIOLET, rand()).multiplyScalar(0.5 + rand() * 0.5).toArray(c, i * 3);
      s[i] = 0.8 + rand() * 1.6;
    }
    dust = pointCloud(p, c, s, 0.55);
    scene.add(dust);
  }

  // Ground grid that fades into fog.
  {
    const size = 40;
    const step = 1;
    const pts = [];
    for (let i = -size / 2; i <= size / 2; i += step) pts.push(-size / 2, 0, i, size / 2, 0, i, i, 0, -size / 2, i, 0, size / 2);
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(pts), 3));
    const grid = new LineSegments(g, new LineBasicMaterial({ color: 0x1b6f8a, transparent: true, opacity: 0.22, fog: true }));
    grid.position.y = -2.9;
    scene.add(grid);
  }

  // Layout. On wide screens the mesh is placed inside the shield of the
  // Higgsfield key visual underneath (object-fit: cover, object-position 70%),
  // so the still and the live scene read as one composition.
  const IMG = { w: 2240, h: 960, posX: 0.7, shieldX: 0.74, shieldY: 0.42, shieldH: 0.74 };
  const viewH = 2 * camera.position.z * Math.tan((camera.fov * Math.PI) / 360);
  let wide = true;
  const resize = () => {
    const { clientWidth: w, clientHeight: h } = canvas;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    wide = camera.aspect > 1.15;
    if (wide) {
      const s = Math.max(w / IMG.w, h / IMG.h);
      const sx = IMG.shieldX * IMG.w * s - (IMG.w * s - w) * IMG.posX;
      const sy = IMG.shieldY * IMG.h * s - (IMG.h * s - h) * 0.5;
      const worldPerPx = viewH / h;
      rig.position.set((sx - w / 2) * worldPerPx, (h / 2 - sy) * worldPerPx, 0);
      const shieldWorld = IMG.shieldH * IMG.h * s * worldPerPx;
      rig.scale.setScalar(Math.min(Math.max((shieldWorld * 0.56) / 3.2, 0.55), 1.4));
    } else {
      rig.position.set(0, 1.4, 0);
      rig.scale.setScalar(0.62);
    }
  };
  new ResizeObserver(resize).observe(canvas);
  resize();

  const pointer = { x: 0, y: 0, tx: 0, ty: 0 };
  window.addEventListener(
    "pointermove",
    (e) => {
      pointer.tx = (e.clientX / window.innerWidth) * 2 - 1;
      pointer.ty = (e.clientY / window.innerHeight) * 2 - 1;
    },
    { passive: true },
  );

  const tmp = new Vector3();
  const nearest = Array.from({ length: providers }, () => new Vector3());
  // Every third unique shell vertex is a candidate routing endpoint.
  const sampledVerts = coreVerts.filter((_, k) => k % 3 === 0);
  const rotatedVerts = sampledVerts.map(() => new Vector3());
  const shellQuat = new Quaternion();
  const nodeWorld = Array.from({ length: providers }, () => new Vector3());
  let running = false;
  let rafId = 0;
  let last = performance.now();
  let time = 0;

  const frame = (now) => {
    if (!running) return;
    const dt = Math.min((now - last) / 1000, 0.05);
    last = now;
    time += dt;

    pointer.x += (pointer.tx - pointer.x) * 0.04;
    pointer.y += (pointer.ty - pointer.y) * 0.04;
    camera.position.x = pointer.x * 0.35;
    camera.position.y = -pointer.y * 0.22;
    camera.lookAt(0, 0, 0);

    shell.rotation.y = time * 0.12;
    shell.rotation.x = Math.sin(time * 0.2) * 0.12;
    inner.rotation.y = -time * 0.3;
    inner.rotation.z = time * 0.17;
    const pulse = 1 + Math.sin(time * 1.6) * 0.025;
    shell.scale.setScalar(pulse);

    // Orbit node positions (rig space). Ring tilts are constant: quaternions
    // are built once at setup (ringQuat), not from Euler angles per node.
    for (let i = 0; i < providers; i++) {
      const n = orbitNodes[i];
      const a = n.phase + time * n.ring.speed;
      tmp.set(Math.cos(a) * (n.ring.r + n.jitter), 0, Math.sin(a) * (n.ring.r + n.jitter));
      tmp.applyQuaternion(n.ring.quat);
      tmp.toArray(orbitPos, i * 3);
      nodeWorld[i].copy(tmp);
    }
    orbitPoints.geometry.attributes.position.needsUpdate = true;

    // Rotate the sampled core vertices once per frame (not once per node).
    shellQuat.setFromEuler(shell.rotation);
    for (let j = 0; j < sampledVerts.length; j++) {
      rotatedVerts[j].copy(sampledVerts[j]).applyQuaternion(shellQuat).multiplyScalar(pulse);
    }

    // Nearest rotated core vertex per node -> routing link.
    for (let i = 0; i < providers; i++) {
      let best = 0;
      let bestD = Infinity;
      for (let j = 0; j < rotatedVerts.length; j++) {
        const d = rotatedVerts[j].distanceToSquared(nodeWorld[i]);
        if (d < bestD) {
          bestD = d;
          best = j;
        }
      }
      nearest[i].copy(rotatedVerts[best]);
      nodeWorld[i].toArray(linkPos, i * 6);
      nearest[i].toArray(linkPos, i * 6 + 3);
    }
    links.geometry.attributes.position.needsUpdate = true;

    for (let i = 0; i < packetCount; i++) {
      const pk = packets[i];
      pk.t += pk.v * dt;
      if (pk.t >= 1) {
        pk.t = 0;
        pk.node = Math.floor(rand() * providers);
      }
      tmp.copy(nodeWorld[pk.node]).lerp(nearest[pk.node], pk.t * pk.t);
      tmp.toArray(packetPos, i * 3);
    }
    packetPoints.geometry.attributes.position.needsUpdate = true;

    dust.rotation.y = time * 0.01;

    renderer.render(scene, camera);
    rafId = requestAnimationFrame(frame);
  };

  // Exactly one loop may exist. pause() cancels the queued frame: a browser
  // holds rAF callbacks while the tab is hidden and fires them on return, so
  // a flag alone let each hide/show cycle start one more concurrent loop.
  const play = () => {
    if (running) return;
    running = true;
    last = performance.now();
    rafId = requestAnimationFrame(frame);
  };
  const pause = () => {
    running = false;
    if (rafId !== 0) cancelAnimationFrame(rafId);
    rafId = 0;
  };

  let onScreen = true;
  new IntersectionObserver(([e]) => {
    onScreen = e.isIntersecting;
    onScreen && !document.hidden ? play() : pause();
  }).observe(canvas);
  document.addEventListener("visibilitychange", () => (onScreen && !document.hidden ? play() : pause()));

  play();
  // Once the first frame is up, let the mesh take over from the still image.
  requestAnimationFrame(() => {
    const still = document.querySelector(".hero-fallback");
    if (still) {
      still.style.transition = "opacity 1.2s ease";
      still.style.opacity = wide ? "0.42" : "0.2";
    }
    canvas.style.opacity = wide ? "1" : "0.55";
  });
}

if (canvas && !reduceMotion) {
  canvas.style.opacity = "0";
  canvas.style.transition = "opacity 1.2s ease";
  start();
}
