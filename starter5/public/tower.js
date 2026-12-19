import { createPenjinak, stepPenjinak, drawPenjinak } from './penjinak.js';

// Tiga tingkat menara. Lantai 1 dan 2 memakai panel tunggal; puncak adalah Guardian Eigen.
export const floors = [
  { name: 'Altar Ortonormal', ink: '#8fe3d2', dim: '#3f8f8a', dark: '#1f4a4f', done: f => f.subspace_verified && f.ortho_gate_unlocked },
  { name: 'Ruang Cermin', ink: '#ffd479', dim: '#b98a4a', dark: '#5a4030', done: f => f.mirror_puzzle_solved },
  { name: 'Puncak Menara', ink: '#ff9fb0', dim: '#a8566f', dark: '#4d2940', done: f => f.tower_boss_defeated },
];
const TILE = 16;
const PANEL = { x: 7, y: 4 };
const STRIKE_MS = 400;
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
const edge = '#141a2b', wall = '#3b4560', wallLit = '#4d5a7c', stone = '#8a93ad', gold = '#d9b25f';

function box(c, color, x, y, w, h) { c.fillStyle = color; c.fillRect(x, y, w, h); }
function poly(c, color, points) {
  c.fillStyle = color; c.beginPath(); c.moveTo(...points[0]);
  for (const p of points.slice(1)) c.lineTo(...p);
  c.closePath(); c.fill();
}
// Kristal: belah ketupat dengan sisi terang dan sisi gelap.
function crystal(c, x, y, w, h, ink, dim, glow, lean = 0) {
  poly(c, dim, [[x + lean, y - h], [x + w, y], [x - lean, y + h], [x - w, y]]);
  poly(c, ink, [[x + lean, y - h], [x + w, y], [x, y]]);
  if (glow) { box(c, '#ffffffb0', x - 1, y - h + 4, 2, Math.max(2, h - 6)); }
}

function floorWalls(c, p) {
  box(c, edge, 0, 0, 240, 160);
  for (let y = 0; y < 64; y += 9) for (let x = -18 + (y / 9 % 2) * 15; x < 240; x += 30) {
    box(c, wall, x, y, 29, 8); box(c, wallLit, x + 1, y, 27, 1);
  }
  for (let y = 63; y < 160; y += 9) for (let x = -16 + (Math.floor(y / 9) % 2) * 12; x < 240; x += 24) {
    box(c, y < 110 ? '#454f6c' : '#3a435e', x, y, 23, 8); box(c, '#586588', x + 1, y, 21, 1);
  }
  box(c, edge, 2, 61, 236, 4); box(c, stone, 3, 61, 234, 1);
  for (const x of [0, 231]) box(c, edge, x, 60, 9, 95);
  // Lantai batu dengan garis tengah menuju panel.
  for (let x = 22; x < 218; x += 14) box(c, '#59627f', x, 104, 6, 1);
  for (let x = 26; x < 214; x += 28) box(c, '#4b5470', x, 124, 22, 1);
  box(c, p.dark, 104, 66, 2, 30); box(c, p.dim, 105, 66, 1, 30);
  for (const x of [3, 225]) { box(c, p.dim, x, 145, 12, 10); box(c, p.ink, x + 4, 148, 4, 2); }
}

function passage(c, side, p, open) {
  const x = side === 'left' ? 5 : 209;
  box(c, edge, x, 78, 26, 39); box(c, stone, x + 1, 79, 24, 37);
  box(c, '#242c42', x + 3, 82, 20, 29);
  if (open) for (let i = 0; i < 5; i++) box(c, '#9c9688', x + 4, 90 + i * 4, 18, 1);
  else for (let i = 0; i < 4; i++) { box(c, gold, x + 3, 83 + i * 6, 20, 5); box(c, '#6b5320', x + 3, 87 + i * 6, 20, 1); }
  box(c, open ? p.ink : '#db8378', x + 9, 79, 8, 2);
}

// Lantai 1: altar dan tiga kristal. Sebelum terverifikasi kristal saling miring; sesudahnya tegak lurus.
function altar(c, p, done, tick) {
  const base = [[62, 70], [112, 56], [162, 70]];
  box(c, edge, 44, 58, 136, 20); box(c, '#6b7590', 46, 59, 132, 3);
  for (const [x, y] of base) {
    box(c, edge, x - 14, y - 2, 28, 12); box(c, '#59627f', x - 12, y - 1, 24, 9); box(c, '#727d9c', x - 12, y - 1, 24, 1);
  }
  const pulse = Math.floor(tick / 3) % 2;
  if (done) {
    // Tiga sumbu ortonormal: vertikal, mendatar, dan diagonal kedalaman.
    crystal(c, 62, 42, 7, 20, p.ink, p.dim, pulse === 0);
    box(c, p.ink, 84, 40, 24, 3); poly(c, p.ink, [[108, 37], [114, 41], [108, 45]]);
    poly(c, p.dim, [[134, 36], [152, 26], [156, 30], [138, 40]]);
    box(c, '#ffffff70', 60, 26, 2, 26);
  } else {
    crystal(c, 62, 44, 7, 18, p.dim, '#2f5f63', false, -7);
    crystal(c, 112, 38, 6, 17, p.dim, '#2f5f63', false, 4);
    crystal(c, 162, 46, 6, 16, p.dim, '#2f5f63', false, 9);
  }
}

function panelMarker(c, p, done) {
  const x = PANEL.x * TILE + 8, y = (PANEL.y + 1) * TILE;
  box(c, edge, x - 9, y - 6, 18, 6);
  box(c, p.dim, x - 8, y - 5, 16, 4);
  box(c, done ? '#aff0af' : p.ink, x - 4, y - 4, 8, 2);
  box(c, p.ink, x - 1, y + 1, 2, 2);
}

function tracer(c, color, from, to) {
  c.strokeStyle = color;
  c.lineWidth = 2;
  c.beginPath(); c.moveTo(...from); c.lineTo(...to); c.stroke();
}

// Sumbu y di kanvas mengarah ke bawah, kebalikan dari sumbu y pada vektor.
function mirrors(c, p, beam, tick) {
  box(c, edge, 34, 56, 14, 30); box(c, '#59627f', 37, 60, 8, 22);
  box(c, beam ? p.ink : '#6d5a3a', 39, 62, 4, 18);
  poly(c, edge, [[104, 25], [132, 53], [126, 59], [98, 31]]);
  poly(c, '#b9c6e6', [[106, 29], [128, 51], [125, 54], [103, 32]]);
  box(c, gold, 100, 56, 8, 3);
  box(c, edge, 174, 42, 16, 16); box(c, '#59627f', 176, 44, 12, 12);
  box(c, beam ? p.ink : '#3a3f55', 179, 47, 6, 6);
  if (beam) {
    const mirror = [122, 50];
    const [x, y] = beam;
    const end = [mirror[0] + 20 * x, mirror[1] - 20 * y];
    const color = reducedMotion.matches || tick % 4 < 2 ? p.ink : '#fff3c4';
    tracer(c, color, [45, 70], mirror);
    tracer(c, color, mirror, end);
  }
}

function guardian(c, p, hp) {
  const x = 118;
  if (hp === 0) {
    box(c, '#242c42', 96, 65, 44, 10); box(c, p.dim, 100, 63, 36, 3);
    return;
  }
  poly(c, edge, [[x - 34, 30], [x - 12, 16], [x + 12, 16], [x + 34, 30], [x + 34, 64], [x, 75], [x - 34, 64]]);
  poly(c, p.dark, [[x - 30, 32], [x - 10, 20], [x + 10, 20], [x + 30, 32], [x + 30, 62], [x, 71], [x - 30, 62]]);
  for (let i = 0; i < hp; i++) box(c, p.ink, x - 21 + i * 15, 6, 12, 4);
  for (const [dx, dy] of [[-12, -8], [4, -8], [-12, 4], [4, 4]]) {
    box(c, '#101524', x + dx, 44 + dy, 14, 10); box(c, p.dim, x + dx + 1, 45 + dy, 12, 8);
  }
  box(c, hp < 3 ? '#ffffff' : p.ink, x - 9, 37, 4, 4); box(c, hp < 2 ? '#ffffff' : p.ink, x + 7, 37, 4, 4);
}

function guardianStrike(c, p, time, assault) {
  const elapsed = Math.max(0, time - assault.start);
  const hit = Math.floor(elapsed / STRIKE_MS);
  if (hit >= (assault.reflected ? 1 : 3)) return;
  const phase = elapsed % STRIKE_MS / STRIKE_MS;
  const progress = assault.reflected ? 1 - Math.abs(2 * phase - 1) : phase;
  const x = 139 - Math.round(18 * progress), y = 89 - Math.round(32 * progress);
  crystal(c, x, y, 3, 5, assault.reflected ? '#ffce85' : '#fff0ea', p.dim, true);
}

function interior(c, floor, flags, time, beam, assault) {
  const p = floors[floor], tick = Math.floor(time / 150);
  const done = p.done(flags);
  floorWalls(c, p);
  if (floor === 0) altar(c, p, done, tick);
  else if (floor === 1) mirrors(c, p, done ? beam : null, tick);
  else {
    const hits = assault && !assault.reflected && !reducedMotion.matches
      ? (assault.start === null ? 0 : Math.floor(Math.max(0, time - assault.start) / STRIKE_MS)) : 3;
    guardian(c, p, done ? Math.max(0, 3 - hits) : 3);
    if (assault?.start != null && !reducedMotion.matches) guardianStrike(c, p, time, assault);
  }
  panelMarker(c, p, done);
  passage(c, 'left', p, true);
  if (floor < 2) passage(c, 'right', p, done);
  else if (done) { box(c, gold, 206, 80, 24, 36); box(c, '#fff3c4', 212, 88, 12, 20); }
}

export class Tower {
  constructor(canvas) { this.ctx = canvas.getContext('2d'); this.player = createPenjinak(); this.enter(0); }
  enter(floor, back = false) { this.floor = floor; this.x = back ? 12 : 2; this.y = 6; this.assault = null; }
  state() { return { x: this.x, y: this.y, cameraX: 0, cameraY: 0 }; }
  nearPanel() { return this.x === PANEL.x && this.y === PANEL.y; }
  stageVictory() { this.assault = { start: null, reflected: false }; }
  playVictory() { if (this.assault?.start === null) this.assault.start = performance.now(); }
  tryOrdinaryAttack() { this.assault = { start: performance.now(), reflected: true }; }
  walkable(x, y) { return (x >= 2 && x <= 12 && y >= 4 && y <= 7) || ((x === 1 || (x === 13 && this.floor < 2)) && y === 6); }
  move(dx, dy, flags) {
    const x = this.x + dx, y = this.y + dy;
    const clear = this.walkable(x, y) && !(dx && dy && (!this.walkable(x, this.y) || !this.walkable(this.x, y)));
    stepPenjinak(this.player, dx, dy, clear && (x !== 13 || floors[this.floor].done(flags)));
    if (!clear) return;
    if (x === 1) { if (this.floor === 0) return 'outside'; this.enter(this.floor - 1, true); return; }
    if (x === 13) { if (floors[this.floor].done(flags)) this.enter(this.floor + 1); else return 'locked'; return; }
    this.x = x; this.y = y;
  }
  draw(time, flags) { interior(this.ctx, this.floor, flags, time, this.beam, this.assault); drawPenjinak(this.ctx, this.player, this.x * TILE + 8, (this.y + 1) * TILE, time); }
}
