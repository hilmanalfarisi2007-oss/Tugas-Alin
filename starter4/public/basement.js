import { createPenjinak, stepPenjinak, drawPenjinak } from './penjinak.js';

export const rooms = [
  { name: 'Brankas determinan', flag: 'vault_unlocked', ink: '#ffbf6e', dim: '#9f6745', dark: '#523c3b' },
  { name: 'Kalibrasi SPL', flag: 'spl_calibrated', ink: '#71dfdc', dim: '#408b94', dark: '#284c5b' },
  { name: 'Lift matriks', flag: 'lift_activated', ink: '#e19bff', dim: '#9469b1', dark: '#51425f' },
  { name: 'Verifikasi rank', flag: 'skill_rank_verified', ink: '#a9e88f', dim: '#659c78', dark: '#355552' },
];
export const labComplete = flags => rooms.every(room => flags[room.flag]);

const TILE = 16;
const metal = '#556478', edge = '#131923', shadow = '#202837', bright = '#91a0ac';
function box(c, color, x, y, w, h) { c.fillStyle = color; c.fillRect(x, y, w, h); }
function polygon(c, color, points) {
  c.fillStyle = color; c.beginPath(); c.moveTo(...points[0]);
  for (const p of points.slice(1)) c.lineTo(...p);
  c.closePath(); c.fill();
}
function plate(c, x, y, w, h, fill = metal) {
  box(c, edge, x, y, w, h); box(c, bright, x+1, y+1, w-2, h-2);
  box(c, fill, x+2, y+2, w-3, h-3); box(c, shadow, x+2, y+h-3, w-3, 2);
}
function pipe(c, x, y, w, h) {
  box(c, edge,x,y+1,w+1,h+2); box(c,metal,x,y,w,h);
  box(c,bright,x+1,y+1,w>h?w-2:1,w>h?1:h-2);
}
function wheel(c,x,y,r,p) {
  for (const [radius,color] of [[r,edge],[r-1,p.dim],[r-3,metal],[r-4,shadow]]) {
    const d=Math.floor(radius*.5);
    polygon(c,color,[[x-d,y-radius],[x+d,y-radius],[x+radius,y-d],[x+radius,y+d],[x+d,y+radius],[x-d,y+radius],[x-radius,y+d],[x-radius,y-d]]);
  }
  box(c,p.ink,x-1,y-r+3,2,2*r-6); box(c,p.ink,x-r+3,y-1,2*r-6,2); plate(c,x-3,y-3,7,7);
}
function machinery(c, room, p, tick, done) {
  if (room===0) {
    plate(c,92,12,56,47); plate(c,97,16,46,38,'#454855'); wheel(c,120,34,16,p);
    for(const y of [20,43]) { plate(c,93,y,9,6); box(c,p.ink,138,y,2,3); }
  } else if (room===1) {
    for(let k=0;k<3;k++) {
      const x=95+k*18, liquid=10+((tick+k*4)%12);
      pipe(c,x+4,5,5,45); plate(c,x,17,15,38); box(c,'#142f41',x+2,20,11,30);
      box(c,p.dim,x+2,50-liquid,11,liquid); box(c,p.ink,x+3,50-liquid,9,2); box(c,'#b0eee4',x+4,23,1,24);
      plate(c,x-1,15,17,5); plate(c,x-1,49,17,6);
    }
  } else if(room===2) {
    plate(c,91,8,58,51); box(c,edge,96,14,48,39);
    for(let k=0;k<7;k++){ const x=96+k*7; box(c,k%2?metal:shadow,x,15,6,37); }
    for(let k=0;k<4;k++) {const y=18+k*8; polygon(c,p.dim,[[98,y],[102,y],[142,y+19],[138,y+19]].map(([x,v])=>[x,Math.min(51,v)]));}
    box(c,p.ink,118,13,3,39); plate(c,99,53,42,5);
  } else {
    plate(c,91,12,58,44); box(c,'#102829',94,15,52,36);
    for(let j=0;j<5;j++) for(let i=0;i<8;i++) {
      box(c,(i*3+j*7+Math.floor(tick/3))%7<3?p.ink:p.dark,97+i*6,18+j*6,4,4);
    }
    pipe(c,96,56,48,4);
  }
  // Sloped control desk with a luminous display and two keys.
  box(c,edge,108,53,24,11); polygon(c,bright,[[109,51],[129,51],[132,57],[106,57]]);
  box(c,metal,108,58,22,4); box(c,edge,110,53,12,3); box(c,done?'#c4f6ae':p.ink,111,53,9,2);
  box(c,p.dim,125,54,2,2); box(c,p.ink,128,54,2,2);
}
function passage(c,side,p,open,stairs) {
  const x=side==='left'?5:209;
  plate(c,x,78,26,39); box(c,edge,x+3,82,20,29);
  if(open) {
    for(let i=0;i<5;i++) box(c,stairs?'#9c9688':'#516375',x+4,90+i*4,18,1);
  } else {
    for(let i=0;i<4;i++) {box(c,metal,x+3,83+i*6,20,5);box(c,p.dark,x+3,87+i*6,20,1);}
  }
  box(c,open?p.ink:'#db8378',x+9,79,8,2);
  for(let i=0;i<3;i++) box(c,p.dim,x+5+i*6,113,3,2);
}
function interior(c,room,flags,time) {
  const p=rooms[room], tick=Math.floor(time/150), done=!!flags[p.flag];
  box(c,edge,0,0,240,160);
  // Offset masonry courses, industrial roof beams and inset cable channels.
  for(let y=0;y<64;y+=9) for(let x=-18+(y/9%2)*15;x<240;x+=30){
    box(c,['#323c4d','#384253','#354151'][(Math.abs(x)+y)%3],x,y,29,8);box(c,'#465063',x+1,y,27,1);
  }
  for(let y=63;y<160;y+=9) for(let x=-16+(Math.floor(y/9)%2)*12;x<240;x+=24){
    box(c,['#344051','#384555','#3b4757'][(Math.abs(x*7+y))%3],x,y,23,8);box(c,'#455363',x+1,y,21,1);
  }
  pipe(c,0,5,240,4); pipe(c,19,9,5,52); pipe(c,213,9,5,52);
  for(const x of [13,204]) {plate(c,x,13,22,5);plate(c,x,46,22,5);}
  for(const x of [36,171]) {
    plate(c,x,18,33,28);box(c,edge,x+3,21,27,21);
    for(let y=23;y<41;y+=4) box(c,metal,x+4,y,25,2);
    plate(c,x+9,9,15,6);box(c,p.ink,x+12,12,9,2);
  }
  box(c,edge,2,61,236,4);box(c,metal,3,61,234,1);
  for(const x of [0,231]) {plate(c,x,60,9,95);}
  for(const y of [76,121]) {box(c,p.dark,31,y,178,2);box(c,p.dim,32,y,176,1);}
  // Inlaid brass route to the instrument bay, with a grated service trench.
  for(const x of [98,140]) {box(c,p.dark,x,65,2,32);box(c,p.dim,x,65,1,32);}
  for(let x=27;x<214;x+=12) box(c,'#64717b',x,103,4,1);
  plate(c,37,133,166,9);box(c,edge,40,135,160,4);
  for(let x=42;x<200;x+=5) box(c,metal,x,135,2,4);
  for(const x of [39,177]) {plate(c,x,54,24,7);box(c,p.dim,x+3,56,18,2);}
  machinery(c,room,p,tick,done); passage(c,'left',p,true,room===0);
  if(room<3) passage(c,'right',p,done,false);
  else passage(c,'right',p,labComplete(flags),true);
  for(const x of [3,225]){plate(c,x,145,12,10);box(c,p.ink,x+4,148,4,2);}
}

export class Basement {
  constructor(canvas) { this.ctx=canvas.getContext('2d'); this.player=createPenjinak(); this.enter(0); }
  enter(room, back=false) {this.room=room; this.x=back?12:2; this.y=6;}
  state() {return {x:this.x,y:this.y,cameraX:0,cameraY:0};}
  nearPanel() {return this.x===7 && this.y===4;}
  nearTowerStairs() {return this.room===rooms.length-1 && this.x===12 && this.y===6;}
  walkable(x,y) {return (x>=2 && x<=12 && y>=4 && y<=7) || ((x===1 || (x===13 && this.room<3)) && y===6);}
  move(dx,dy,flags) {
    const x=this.x+dx,y=this.y+dy;
    const clear=this.walkable(x,y) && !(dx && dy && (!this.walkable(x,this.y)||!this.walkable(this.x,y)));
    stepPenjinak(this.player,dx,dy,clear && (x!==13 || flags[rooms[this.room].flag]));
    if(!clear) return;
    if(x===1) {if(this.room===0) return 'outside'; this.enter(this.room-1,true);return;}
    if(x===13) {if(flags[rooms[this.room].flag]) this.enter(this.room+1);else return 'locked';return;}
    this.x=x;this.y=y;
  }
  draw(time,flags) {interior(this.ctx,this.room,flags,time); drawPenjinak(this.ctx,this.player,this.x*TILE+8,(this.y+1)*TILE,time);}
}
