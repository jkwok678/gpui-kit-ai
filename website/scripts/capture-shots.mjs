#!/usr/bin/env node

import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SCRIPT_DIR = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_DEMO_DIR = path.resolve(SCRIPT_DIR, '../site/public/demo');
const DEFAULT_OUT_DIR = path.resolve(SCRIPT_DIR, '../site/public/shots');

const DEMOS = [
  { id: 'playground', width: 720, height: 760 },
  { id: 'reasoning', width: 720, height: 240 },
  { id: 'tool-call', width: 720, height: 340 },
  { id: 'approval', width: 720, height: 240 },
  { id: 'plan', width: 720, height: 240 },
  { id: 'prompt-input', width: 720, height: 260 },
];

const MIME_TYPES = {
  '.css': 'text/css; charset=utf-8',
  '.html': 'text/html; charset=utf-8',
  '.ico': 'image/x-icon',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
};

const READY_TIMEOUT_MS = 30_000;
const READY_GRACE_MS = 5_000;
const LOAD_TIMEOUT_MS = 20_000;
const CDP_TIMEOUT_MS = 30_000;
const LIGHT_SETTLE_MS = 1_500;
const DARK_SETTLE_MS = 600;

function printUsage() {
  console.log(`Usage: node website/scripts/capture-shots.mjs [options]

Options:
  --demo-dir <dir>   Directory containing demo.html and WASM bundle
                     (default: website/site/public/demo)
  --out-dir <dir>    Output directory for PNG screenshots
                     (default: website/site/public/shots)
  --verify-only      Render and check all demos without writing PNG files
  -h, --help         Show this help message`);
}

function parseArgs(argv) {
  let demoDir = DEFAULT_DEMO_DIR;
  let outDir = DEFAULT_OUT_DIR;
  let verifyOnly = false;

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--demo-dir') {
      const value = argv[++i];
      if (!value) throw new Error('--demo-dir requires a path');
      demoDir = path.resolve(value);
    } else if (arg.startsWith('--demo-dir=')) {
      demoDir = path.resolve(arg.slice('--demo-dir='.length));
    } else if (arg === '--out-dir') {
      const value = argv[++i];
      if (!value) throw new Error('--out-dir requires a path');
      outDir = path.resolve(value);
    } else if (arg.startsWith('--out-dir=')) {
      outDir = path.resolve(arg.slice('--out-dir='.length));
    } else if (arg === '--verify-only') {
      verifyOnly = true;
    } else if (arg === '-h' || arg === '--help') {
      printUsage();
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }

  return { demoDir, outDir, verifyOnly };
}

function findChrome() {
  if (process.env.CHROME_PATH) {
    if (!fs.existsSync(process.env.CHROME_PATH)) {
      throw new Error(`CHROME_PATH does not exist: ${process.env.CHROME_PATH}`);
    }
    return process.env.CHROME_PATH;
  }

  const macCandidates = [
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Chromium.app/Contents/MacOS/Chromium',
    '/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary',
  ];
  const linuxPaths = [
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ];
  const pathCandidates =
    process.platform === 'darwin' ? macCandidates : linuxPaths;

  for (const candidate of pathCandidates) {
    if (fs.existsSync(candidate)) return candidate;
  }

  for (const cmd of [
    'google-chrome',
    'google-chrome-stable',
    'chromium',
    'chromium-browser',
  ]) {
    try {
      const resolved = execFileSync('which', [cmd], {
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'ignore'],
      }).trim();
      if (resolved && fs.existsSync(resolved)) return resolved;
    } catch {
      // Try next binary name.
    }
  }

  throw new Error(
    'Could not find Chrome or Chromium. Install it or set CHROME_PATH.',
  );
}

function startServer(demoDir) {
  const root = path.resolve(demoDir);

  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      if (req.method !== 'GET' && req.method !== 'HEAD') {
        res.writeHead(405, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Method Not Allowed');
        return;
      }

      let pathname;
      try {
        const url = new URL(req.url ?? '/', 'http://127.0.0.1');
        pathname = decodeURIComponent(url.pathname);
      } catch {
        res.writeHead(400, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Bad Request');
        return;
      }

      const relPath = pathname === '/' ? 'demo.html' : pathname.replace(/^\/+/, '');
      const filePath = path.resolve(root, relPath);
      if (filePath !== root && !filePath.startsWith(root + path.sep)) {
        res.writeHead(403, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Forbidden');
        return;
      }

      fs.stat(filePath, (statErr, stats) => {
        if (statErr || !stats.isFile()) {
          if (pathname === '/favicon.ico') {
            res.writeHead(204);
            res.end();
            return;
          }
          res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
          res.end('Not Found');
          return;
        }

        const ext = path.extname(filePath).toLowerCase();
        const contentType = MIME_TYPES[ext] ?? 'application/octet-stream';
        res.writeHead(200, {
          'Content-Type': contentType,
          'Content-Length': stats.size,
          'Cache-Control': 'no-store',
        });

        if (req.method === 'HEAD') {
          res.end();
          return;
        }

        const stream = fs.createReadStream(filePath);
        stream.on('error', () => {
          if (!res.headersSent) {
            res.writeHead(500, { 'Content-Type': 'text/plain; charset=utf-8' });
          }
          res.end('Internal Server Error');
        });
        stream.pipe(res);
      });
    });

    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const address = server.address();
      resolve({ server, port: address.port });
    });
  });
}

function launchChrome(chromePath, userDataDir) {
  const args = [
    '--headless=new',
    '--remote-debugging-port=0',
    `--user-data-dir=${userDataDir}`,
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-background-networking',
    '--disable-sync',
    '--disable-extensions',
    '--mute-audio',
    '--hide-scrollbars',
    '--enable-webgl',
    '--ignore-gpu-blocklist',
    '--force-device-scale-factor=2',
  ];

  if (process.platform === 'linux') {
    args.push('--disable-gpu-sandbox');
  }

  args.push('about:blank');

  const proc = spawn(chromePath, args, {
    stdio: ['ignore', 'ignore', 'pipe'],
  });

  const wsUrlPromise = new Promise((resolve, reject) => {
    let stderr = '';
    const timer = setTimeout(() => {
      reject(new Error(`Timed out waiting for Chrome DevTools endpoint.\n${stderr}`));
    }, 15_000);

    const onData = (chunk) => {
      stderr += chunk.toString('utf8');
      const match = stderr.match(/DevTools listening on (ws:\/\/\S+)/);
      if (match) {
        clearTimeout(timer);
        proc.stderr.off('data', onData);
        resolve(match[1]);
      }
    };

    proc.stderr.on('data', onData);
    proc.once('error', (err) => {
      clearTimeout(timer);
      reject(err);
    });
    proc.once('exit', (code, signal) => {
      clearTimeout(timer);
      reject(
        new Error(
          `Chrome exited before DevTools started (code=${code}, signal=${signal}).\n${stderr}`,
        ),
      );
    });
  });

  return { proc, wsUrlPromise };
}

async function stopChrome(proc) {
  if (!proc || proc.exitCode !== null || proc.signalCode !== null) return;

  await new Promise((resolve) => {
    const killTimer = setTimeout(() => {
      try {
        proc.kill('SIGKILL');
      } catch {
        // Process already exited.
      }
    }, 3_000);

    proc.once('exit', () => {
      clearTimeout(killTimer);
      resolve();
    });

    try {
      proc.kill('SIGTERM');
    } catch {
      clearTimeout(killTimer);
      resolve();
    }
  });
}

class CdpClient {
  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.listeners = new Map();

    ws.addEventListener('message', (event) => {
      const msg = JSON.parse(String(event.data));
      if (msg.id !== undefined) {
        const entry = this.pending.get(msg.id);
        if (!entry) return;
        this.pending.delete(msg.id);
        clearTimeout(entry.timer);
        if (msg.error) {
          entry.reject(new Error(`CDP ${entry.method}: ${msg.error.message}`));
        } else {
          entry.resolve(msg.result);
        }
        return;
      }

      if (msg.method) {
        const handlers = this.listeners.get(msg.method);
        if (!handlers) return;
        for (const handler of [...handlers]) {
          handler(msg.params, msg.sessionId);
        }
      }
    });

    ws.addEventListener('close', () => {
      for (const entry of this.pending.values()) {
        clearTimeout(entry.timer);
        entry.reject(new Error(`CDP connection closed during ${entry.method}`));
      }
      this.pending.clear();
    });
  }

  static async connect(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        ws.close();
        reject(new Error(`Timed out connecting to CDP at ${wsUrl}`));
      }, 10_000);
      ws.addEventListener('open', () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      ws.addEventListener('error', (event) => {
        clearTimeout(timer);
        reject(new Error(`Failed to connect to CDP at ${wsUrl}: ${event.message ?? 'error'}`));
      }, { once: true });
    });
    return new CdpClient(ws);
  }

  send(method, params = {}, sessionId) {
    const id = this.nextId++;
    const payload = { id, method, params };
    if (sessionId) payload.sessionId = sessionId;

    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`Timed out waiting for CDP response: ${method}`));
      }, CDP_TIMEOUT_MS);

      this.pending.set(id, { resolve, reject, timer, method });
      this.ws.send(JSON.stringify(payload));
    });
  }

  on(method, handler) {
    let handlers = this.listeners.get(method);
    if (!handlers) {
      handlers = new Set();
      this.listeners.set(method, handlers);
    }
    handlers.add(handler);
    return () => handlers.delete(handler);
  }

  onceEvent(method, sessionId, timeoutMs) {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        off();
        reject(new Error(`Timed out waiting for CDP event: ${method}`));
      }, timeoutMs);

      const off = this.on(method, (params, eventSessionId) => {
        if (sessionId && eventSessionId !== sessionId) return;
        clearTimeout(timer);
        off();
        resolve(params);
      });
    });
  }

  close() {
    this.ws.close();
  }
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function formatRemoteObject(obj) {
  if (!obj) return '';
  if (typeof obj.value === 'string') return obj.value;
  if (obj.value !== undefined) return String(obj.value);
  return obj.description ?? obj.type ?? '';
}

async function evaluate(cdp, sessionId, expression, awaitPromise = false) {
  const result = await cdp.send(
    'Runtime.evaluate',
    {
      expression,
      returnByValue: true,
      awaitPromise,
    },
    sessionId,
  );
  if (result.exceptionDetails) {
    const desc =
      result.exceptionDetails.exception?.description ??
      result.exceptionDetails.text ??
      'Evaluation failed';
    throw new Error(desc);
  }
  return result.result?.value;
}

async function waitForDemoReady(cdp, sessionId, demoId) {
  const deadline = Date.now() + READY_TIMEOUT_MS;
  let canvasReadyAt = null;

  while (Date.now() < deadline) {
    const state = await evaluate(
      cdp,
      sessionId,
      `(() => {
        const canvas = document.querySelector('canvas');
        const rect = canvas ? canvas.getBoundingClientRect() : null;
        const hasCanvas = Boolean(rect && rect.width > 0 && rect.height > 0);
        const readyDemo = window.__gpuiReadyDemo ?? null;
        const hasThemeFn = typeof window.__gpuiSetTheme === 'function';
        return { hasCanvas, readyDemo, hasThemeFn };
      })()`,
    );

    if (state?.hasCanvas) {
      if (state.readyDemo === demoId || state.readyDemo === true) {
        return state;
      }
      if (state.hasThemeFn) {
        if (canvasReadyAt === null) {
          canvasReadyAt = Date.now();
        } else if (Date.now() - canvasReadyAt >= READY_GRACE_MS) {
          return state;
        }
      }
    }

    await sleep(100);
  }

  throw new Error(`Demo "${demoId}" did not become ready within ${READY_TIMEOUT_MS}ms`);
}

async function waitForSettle(cdp, sessionId, ms) {
  await sleep(ms);
  await evaluate(
    cdp,
    sessionId,
    'new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)))',
    true,
  );
}

async function capturePng(cdp, sessionId, outPath, verifyOnly) {
  const { data } = await cdp.send('Page.captureScreenshot', { format: 'png' }, sessionId);
  const buffer = Buffer.from(data, 'base64');
  if (buffer.length === 0) {
    throw new Error(`Captured empty PNG for ${path.basename(outPath)}`);
  }
  if (!verifyOnly) {
    fs.writeFileSync(outPath, buffer);
  }
  return buffer.length;
}

function formatBytes(bytes) {
  return `${(bytes / 1024).toFixed(1)} KiB`;
}

function printSummary(results, verifyOnly) {
  const modeLabel = verifyOnly ? 'Verified (no files written)' : 'Captured';
  console.log(`\n${modeLabel} ${results.length} screenshots:\n`);
  console.log(
    `${'Demo'.padEnd(14)} ${'Theme'.padEnd(7)} ${'CSS Size'.padEnd(10)} ${'Size'.padStart(10)}  Target`,
  );
  console.log('-'.repeat(76));
  for (const row of results) {
    console.log(
      `${row.id.padEnd(14)} ${row.theme.padEnd(7)} ${row.dimensions.padEnd(10)} ${formatBytes(row.bytes).padStart(10)}  ${row.outPath}`,
    );
  }
}

async function main() {
  if (typeof WebSocket !== 'function') {
    throw new Error('Global WebSocket is required (use Node.js 22+).');
  }

  const { demoDir, outDir, verifyOnly } = parseArgs(process.argv.slice(2));
  const demoHtmlPath = path.join(demoDir, 'demo.html');
  if (!fs.existsSync(demoHtmlPath)) {
    throw new Error(`Missing demo.html in ${demoDir}`);
  }

  if (!verifyOnly) {
    fs.mkdirSync(outDir, { recursive: true });
  }

  const chromePath = findChrome();
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'gpui-capture-shots-'));
  const { server, port } = await startServer(demoDir);
  let proc = null;
  let cdp = null;

  const errors = [];
  const results = [];
  let activeLabel = 'startup';

  const cleanup = async () => {
    try {
      cdp?.close();
    } catch {
      // Ignore close errors during shutdown.
    }
    await stopChrome(proc);
    await new Promise((resolve) => server.close(() => resolve()));
    fs.rmSync(userDataDir, { recursive: true, force: true });
  };

  const onSignal = async (signal) => {
    await cleanup();
    process.exit(signal === 'SIGINT' ? 130 : 143);
  };
  process.once('SIGINT', onSignal);
  process.once('SIGTERM', onSignal);

  try {
    const launched = launchChrome(chromePath, userDataDir);
    proc = launched.proc;
    const wsUrl = await launched.wsUrlPromise;
    cdp = await CdpClient.connect(wsUrl);

    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', {
      targetId,
      flatten: true,
    });

    cdp.on('Runtime.exceptionThrown', (params, eventSessionId) => {
      if (eventSessionId !== sessionId) return;
      const details = params.exceptionDetails;
      const message =
        details.exception?.description ?? details.text ?? 'Unhandled runtime exception';
      errors.push(`[${activeLabel}] exception: ${message}`);
    });

    cdp.on('Runtime.consoleAPICalled', (params, eventSessionId) => {
      if (eventSessionId !== sessionId || params.type !== 'error') return;
      const text = (params.args ?? []).map(formatRemoteObject).join(' ');
      errors.push(`[${activeLabel}] console.error: ${text}`);
    });

    cdp.on('Log.entryAdded', (params, eventSessionId) => {
      if (eventSessionId !== sessionId || params.entry?.level !== 'error') return;
      errors.push(`[${activeLabel}] log.error: ${params.entry.text}`);
    });

    await cdp.send('Page.enable', {}, sessionId);
    await cdp.send('Runtime.enable', {}, sessionId);
    await cdp.send('Log.enable', {}, sessionId);

    await cdp.send(
      'Page.addScriptToEvaluateOnNewDocument',
      {
        source: `
          window.__gpuiReadyDemo = null;
          window.addEventListener('message', (event) => {
            if (event.data && event.data.type === 'gpui-ready') {
              window.__gpuiReadyDemo = event.data.demo ?? true;
            }
          });
        `,
      },
      sessionId,
    );

    const navigateAndWait = async (url, demoId) => {
      const loadPromise = cdp.onceEvent('Page.loadEventFired', sessionId, LOAD_TIMEOUT_MS);
      await cdp.send('Page.navigate', { url }, sessionId);
      await loadPromise;
      return waitForDemoReady(cdp, sessionId, demoId);
    };

    for (const demo of DEMOS) {
      const dimensions = `${demo.width}x${demo.height}`;
      const lightUrl = `http://127.0.0.1:${port}/demo.html?demo=${encodeURIComponent(demo.id)}&theme=light`;
      const darkUrl = `http://127.0.0.1:${port}/demo.html?demo=${encodeURIComponent(demo.id)}&theme=dark`;
      const lightPath = path.join(outDir, `${demo.id}-light.png`);
      const darkPath = path.join(outDir, `${demo.id}-dark.png`);

      try {
        activeLabel = `${demo.id}/light`;
        await cdp.send(
          'Emulation.setDeviceMetricsOverride',
          {
            width: demo.width,
            height: demo.height,
            deviceScaleFactor: 0,
            mobile: false,
          },
          sessionId,
        );

        const state = await navigateAndWait(lightUrl, demo.id);
        await waitForSettle(cdp, sessionId, LIGHT_SETTLE_MS);
        const lightBytes = await capturePng(cdp, sessionId, lightPath, verifyOnly);
        results.push({
          id: demo.id,
          theme: 'light',
          dimensions,
          bytes: lightBytes,
          outPath: verifyOnly ? '(verify-only)' : path.relative(process.cwd(), lightPath),
        });

        activeLabel = `${demo.id}/dark`;
        if (state.hasThemeFn) {
          await evaluate(cdp, sessionId, 'window.__gpuiSetTheme(true)', true);
        } else {
          await navigateAndWait(darkUrl, demo.id);
        }
        await waitForSettle(cdp, sessionId, DARK_SETTLE_MS);
        const darkBytes = await capturePng(cdp, sessionId, darkPath, verifyOnly);
        results.push({
          id: demo.id,
          theme: 'dark',
          dimensions,
          bytes: darkBytes,
          outPath: verifyOnly ? '(verify-only)' : path.relative(process.cwd(), darkPath),
        });
      } catch (err) {
        errors.push(`[${activeLabel}] ${err instanceof Error ? err.message : String(err)}`);
      }
    }
  } finally {
    process.off('SIGINT', onSignal);
    process.off('SIGTERM', onSignal);
    await cleanup();
  }

  if (results.length > 0) {
    printSummary(results, verifyOnly);
  }

  if (errors.length > 0) {
    console.error(`\nFailed with ${errors.length} error(s):`);
    for (const err of errors) {
      console.error(`  - ${err}`);
    }
    process.exitCode = 1;
  }
}

main().catch((err) => {
  console.error(err instanceof Error ? err.message : String(err));
  process.exit(1);
});
