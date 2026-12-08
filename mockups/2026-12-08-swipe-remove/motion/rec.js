// encore #16 motion video. Usage:
//   NODE_PATH=/home/bobray/.cache/redshell-deploy-build/node_modules node rec.js <out-dir> <index.html> [left|right]
// Records 720x1600 (page zoom 2, deviceScaleFactor 1) with a yellow finger dot. Recipe:
// ~/projects/galaxy-s4/docs/agent-rules/motion-video-mockups.md
const { chromium } = require('playwright-core');
(async () => {
  const mode = process.argv[4] || 'left';
  const exe = require('path').join(process.env.HOME, '.cache/ms-playwright/chromium-1187/chrome-linux/chrome');
  const b = await chromium.launch({ executablePath: exe });
  const ctx = await b.newContext({ viewport: { width: 720, height: 1600 }, deviceScaleFactor: 1, recordVideo: { dir: process.argv[2], size: { width: 720, height: 1600 } } });
  const p = await ctx.newPage();
  await p.addInitScript(() => { addEventListener('DOMContentLoaded', () => {
    const d = document.createElement('div'); d.id = 'finger';
    d.style.cssText = 'position:fixed;z-index:99;width:38px;height:38px;margin:-19px 0 0 -19px;border-radius:19px;background:rgba(255,214,102,.35);border:2px solid rgba(255,214,102,.9);pointer-events:none;left:-60px;top:-60px;transition:transform .12s,background .12s,opacity .25s';
    document.documentElement.appendChild(d);
    addEventListener('mousemove', e => { d.style.opacity = 1; d.style.left = e.clientX + 'px'; d.style.top = e.clientY + 'px'; }, true);
    addEventListener('mousedown', () => { d.style.opacity = 1; d.style.transform = 'scale(.8)'; d.style.background = 'rgba(255,214,102,.6)'; }, true);
    addEventListener('mouseup', () => { d.style.transform = ''; d.style.background = 'rgba(255,214,102,.35)'; }, true);
  }); });
  const t0 = Date.now();
  await p.goto('file://' + process.argv[3] + '?solo=1&zoom=2' + (mode === 'right' ? '&dir=right' : ''));
  console.log('loaded at', (Date.now() - t0) / 1000);
  const m = p.mouse, W = t => p.waitForTimeout(t);
  const box = async sel => p.locator(sel).first().boundingBox();
  const lift = () => p.evaluate(() => { document.getElementById('finger').style.opacity = 0; });
  let fx = 700, fy = 1560;
  // move or drag at a real pace: ms total, eased
  const glide = async (x1, y1, ms, ease = t => t < .5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2) => {
    const x0 = fx, y0 = fy, st = Date.now();
    for (;;) { const k = Math.min(1, (Date.now() - st) / ms), e = ease(k); await m.move(x0 + (x1 - x0) * e, y0 + (y1 - y0) * e); if (k >= 1) break; await W(8); }
    fx = x1; fy = y1;
  };
  await m.move(fx, fy); await W(mode === 'right' ? 800 : 1300);
  const r = await box('.sw[data-id=coast]');
  const y = r.y + r.height / 2;
  if (mode === 'right') {
    await glide(r.x + 90, y, 450); await W(250); await m.down(); await W(120);
    await glide(r.x + 90 + 2 * 150, y, 800); await W(150);       // past 60 percent
    await glide(r.x + 90 + 2 * 235, y, 350); await W(250); await m.up();
    await lift(); await W(1100);
    await p.evaluate(() => proto.hideToast()); await W(350);
    await p.evaluate(() => proto.endCard('Alternative: swipe <span>right</span> to remove.<br>Same red Remove area, mirrored.'));
    await W(2000);
  } else {
    // 2 slow drag, let go early: springs back
    const sx = r.x + r.width - 50;
    await glide(sx, y, 500); await W(250); await m.down(); await W(150);
    await glide(sx - 2 * 115, y, 1100); await W(450); await m.up(); await W(700);
    await glide(sx, y, 400); await W(200);
    // 3 drag again, past 60 percent: snap, slides off, gap closes
    await m.down(); await W(120);
    await glide(sx - 2 * 160, y, 800); await W(100);
    await glide(sx - 2 * 240, y, 450); await W(300); await m.up();
    await W(500); await lift(); await W(800);
    // 4 tap Undo: the row comes back
    const u = await box('#undo');
    await glide(u.x + u.width / 2, u.y + u.height / 2, 600); await W(250); await m.down(); await W(110); await m.up();
    await W(1300);
    // 5 swipe again fully, let the bar time out (sped up 2x)
    await glide(sx, y, 600); await W(200); await m.down(); await W(100);
    await glide(sx - 2 * 250, y, 600); await W(150); await m.up();
    await W(350); await lift(); await W(500);
    await p.evaluate(() => proto.setFF(2));
    await W(2400);
    // 6 end card
    await W(600);
    await p.evaluate(() => proto.endCard('Swipe left to remove.<br>Forgets where you stopped.<br><span>The file is not touched.</span>'));
    await W(2800);
  }
  console.log('total', (Date.now() - t0) / 1000);
  await ctx.close(); await b.close();
})();
