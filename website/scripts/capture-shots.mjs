#!/usr/bin/env node
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SCRIPT_DIR = path.dirname(fileURLToPath(import.meta.url));
const DEMOS = [
  ['playground', 720, 760],
  ['reasoning', 720, 240],
  ['tool-call', 720, 340],
  ['tool-call-group', 720, 320],
  ['terminal-output', 720, 340],
  ['changed-files', 720, 360],
  ['sources', 720, 230],
  ['approval', 720, 240],
  ['run-error', 720, 370],
  ['checkpoint', 720, 330],
  ['plan', 720, 240],
  ['prompt-input', 720, 260],
  ['suggestions', 720, 250],
  ['message-queue', 720, 280],
  ['context-usage', 720, 220],
];
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };

let demoDir = path.resolve(SCRIPT_DIR, '../site/public/demo');
let outDir = path.resolve(SCRIPT_DIR, '../site/public/shots');
let verifyOnly = false;
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a === '--demo-dir') demoDir = path.resolve(process.argv[++i]);
  else if (a === '--out-dir') outDir = path.resolve(process.argv[++i]);
  else if (a === '--verify-only') verifyOnly = true;
  else if (a === '-h' || a === '--help') {
    console.log('Usage: node website/scripts/capture-shots.mjs [--demo-dir DIR] [--out-dir DIR] [--verify-only]');
    process.exit(0);
  } else throw new Error(`Unknown option: ${a}`);
}

const chrome = [
  process.env.CHROME_PATH,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
].find((p) => p && fs.existsSync(p));
if (!chrome) throw new Error('Chrome/Chromium not found; set CHROME_PATH.');

if (!verifyOnly) fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const srv = http.createServer((req, res) => {
  const name = new URL(req.url ?? '/', 'http://127.0.0.1').pathname.replace(/^\/+/, '') || 'demo.html';
  const file = path.resolve(demoDir, name);
  if (!file.startsWith(demoDir + path.sep) || !fs.existsSync(file)) {
    res.writeHead(name === 'favicon.ico' ? 204 : 404).end();
    return;
  }
  res.writeHead(200, { 'Content-Type': MIME[path.extname(file)] || 'application/octet-stream' });
  fs.createReadStream(file).pipe(res);
}).listen(0, '127.0.0.1');
await new Promise((r) => srv.once('listening', r));
const { port } = srv.address();

const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'gpui-shots-'));
const proc = spawn(chrome, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  '--no-first-run', '--hide-scrollbars', '--mute-audio', '--force-device-scale-factor=2', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });

const wsUrl = await new Promise((resolve, reject) => {
  let buf = '';
  const t = setTimeout(() => reject(new Error('Chrome startup timed out')), 15_000);
  proc.stderr.on('data', (d) => {
    buf += d;
    const m = buf.match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) { clearTimeout(t); resolve(m[1]); }
  });
});

const ws = new WebSocket(wsUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));

let nextId = 0;
const pending = new Map();
const errors = [];
ws.addEventListener('message', ({ data }) => {
  const msg = JSON.parse(String(data));
  if (msg.id) {
    const p = pending.get(msg.id);
    pending.delete(msg.id);
    if (msg.error) p?.reject(new Error(msg.error.message));
    else p?.resolve(msg.result);
  } else if (msg.method === 'Runtime.exceptionThrown') {
    errors.push(msg.params.exceptionDetails.exception?.description || msg.params.exceptionDetails.text);
  } else if (msg.method === 'Runtime.consoleAPICalled' && msg.params.type === 'error') {
    errors.push(msg.params.args.map((a) => a.value ?? a.description).join(' '));
  }
});

const cdp = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
  const id = ++nextId;
  pending.set(id, { resolve, reject });
  ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
});

try {
  const { targetId } = await cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await cdp('Target.attachToTarget', { targetId, flatten: true });
  await cdp('Page.enable', {}, sessionId);
  await cdp('Runtime.enable', {}, sessionId);
  await cdp('Page.addScriptToEvaluateOnNewDocument', {
    source: `window.__gpuiReadyDemo=null;window.addEventListener('message',e=>{if(e.data?.type==='gpui-ready')window.__gpuiReadyDemo=e.data.demo;});`,
  }, sessionId);

  const ev = async (expr) => (await cdp('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true }, sessionId)).result?.value;
  const snap = async (file) => {
    const { data } = await cdp('Page.captureScreenshot', { format: 'png' }, sessionId);
    const buf = Buffer.from(data, 'base64');
    if (!verifyOnly) fs.writeFileSync(file, buf);
    return buf.length;
  };

  for (const [id, width, height] of DEMOS) {
    await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 0, mobile: false }, sessionId);
    await cdp('Page.navigate', { url: `http://127.0.0.1:${port}/demo.html?demo=${id}&theme=light` }, sessionId);
    for (let i = 0; i < 150 && (await ev('window.__gpuiReadyDemo')) !== id; i++) await sleep(100);
    if ((await ev('window.__gpuiReadyDemo')) !== id) throw new Error(`${id} did not become ready`);
    await sleep(1200);
    const lightBytes = await snap(path.join(outDir, `${id}-light.png`));

    await ev('window.__gpuiSetTheme(true)');
    await sleep(600);
    const darkBytes = await snap(path.join(outDir, `${id}-dark.png`));
    console.log(`${id.padEnd(13)} ${width}x${height}  light=${(lightBytes / 1024).toFixed(1)} KiB  dark=${(darkBytes / 1024).toFixed(1)} KiB`);
  }
} finally {
  ws.close();
  await new Promise((r) => { proc.once('exit', r); proc.kill('SIGTERM'); setTimeout(() => { try { proc.kill('SIGKILL'); } catch {} r(); }, 2000); });
  srv.close();
  fs.rmSync(profile, { recursive: true, force: true });
}

if (errors.length) {
  console.error('Console/runtime errors:', errors);
  process.exit(1);
}
