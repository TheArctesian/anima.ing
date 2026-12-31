// Opens every frame of a built board and reports broken pictures and text outside its frame:
// `bun browser/design/board/look.mjs <board>/project [frame.dc.html …]`. The frames named are also saved as pictures beside `project`.
import fs from 'node:fs';
import path from 'node:path';
import { webkit } from '@playwright/test';

const [folder, ...wanted] = process.argv.slice(2);
if (!folder) throw new Error('Name the project folder of the board.');
const project = path.resolve(folder);
const { boards } = JSON.parse(fs.readFileSync(path.join(project, 'canvas.json'), 'utf8'));
const browser = await webkit.launch();
const page = await browser.newPage({ deviceScaleFactor: 1 });
let bad = 0;

for (const [file, { w, h }] of Object.entries(boards)) {
  await page.setViewportSize({ width: w, height: h });
  await page.goto('file://' + path.join(project, file), { waitUntil: 'domcontentloaded' });
  const found = await page.evaluate(async () => {
    const images = [...document.images];
    await Promise.all(images.map((image) => image.complete || new Promise((done) => (image.onload = image.onerror = done))));
    const root = document.querySelector('x-dc > div');
    const frame = root.getBoundingClientRect();
    const outside = [...root.querySelectorAll('h1,h2,span,p,li')].filter((part) => {
      const box = part.getBoundingClientRect();
      return box.right > frame.right - 40 || box.bottom > frame.bottom - 20;
    });
    return { outside: outside.map((part) => part.textContent.slice(0, 40)), broken: images.filter((image) => !image.naturalWidth).length };
  });
  if (found.outside.length || found.broken) {
    bad++;
    console.log(file, JSON.stringify(found));
  }
  if (wanted.includes(file)) {
    await page.evaluate(() => Promise.all([...document.images].map((image) => image.decode())));
    await page.waitForTimeout(800);
    await page.screenshot({ path: path.join(project, '..', file.replace('.dc.html', '.png')) });
  }
}
await browser.close();
console.log(`${Object.keys(boards).length} frames, ${bad} with a fault`);
if (bad) process.exitCode = 1;
