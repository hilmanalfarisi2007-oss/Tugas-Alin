// Rows follow the direction tags in penjinak.aseprite, starting at south.
const rows = [[3, 4, 5], [2, 0, 6], [1, 0, 7]];
const frameMs = 90;
let sheet;

export function createPenjinak() {
  if (!sheet && typeof Image !== 'undefined') {
    sheet = new Image();
    sheet.src = new URL('./sprites/penjinak.png', import.meta.url).href;
  }
  return { row: 0, started: 0, until: -Infinity };
}

export function stepPenjinak(actor, dx, dy, moved, now = performance.now()) {
  if (!dx && !dy) return;
  actor.row = rows[Math.sign(dy) + 1][Math.sign(dx) + 1];
  if (moved && now >= actor.until) actor.started = now;
  actor.until = moved ? now + frameMs * 4 : -Infinity;
}

export function drawPenjinak(ctx, actor, footX, footY, now = performance.now()) {
  ctx.fillStyle = '#283e4055';
  ctx.fillRect(footX - 7, footY - 2, 14, 3);
  if (!sheet?.complete || !sheet.naturalWidth) return;
  const elapsed = Math.max(0, now - actor.started);
  const frame = now < actor.until ? (1 + Math.floor(elapsed / frameMs)) % 4 : 0;
  ctx.drawImage(sheet, frame * 32, actor.row * 36, 32, 36, footX - 16, footY - 33, 32, 36);
}
