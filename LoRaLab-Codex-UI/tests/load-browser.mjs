// Ukur tampilan dashboard nyata saat tes load.py mengirim data.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { setTimeout as delay } from 'node:timers/promises';

const [browser, profile, url, mode] = process.argv.slice(2);
const processBrowser = spawn(browser, [
  '--headless', '--disable-gpu', '--no-first-run', '--disable-background-networking',
  '--remote-debugging-port=0', '--user-data-dir=' + profile, 'about:blank',
], { detached: true, stdio: ['ignore', 'ignore', 'pipe'] });
const closed = once(processBrowser, 'close');
const deadline = AbortSignal.timeout(12000);
const errors = [];
const callbacks = new Map();
let socket;
let seq = 0;
let sessionId;

function cdp(method, params, session = sessionId) {
  const id = ++seq;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      callbacks.delete(id);
      reject(new Error('DevTools timeout ' + method));
    }, 1500);
    callbacks.set(id, message => {
      clearTimeout(timer);
      if (message.error) reject(new Error(message.error.message));
      else resolve(message.result);
    });
    socket.send(JSON.stringify({ id, method, params, sessionId: session }));
  });
}

try {
  const output = createInterface({ input: processBrowser.stderr, signal: deadline });
  let address;
  for await (const line of output) {
    const match = line.match(/DevTools listening on (ws:\/\/\S+)/);
    if (match) {
      address = match[1];
      break;
    }
  }
  processBrowser.stderr.resume();
  assert(address, 'DevTools Brave tidak tersedia');
  socket = new WebSocket(address);
  await once(socket, 'open', { signal: deadline });
  socket.addEventListener('message', event => {
    const message = JSON.parse(event.data);
    const callback = callbacks.get(message.id);
    callbacks.delete(message.id);
    callback?.(message);
    if (message.method === "Runtime.exceptionThrown") errors.push(message.params.exceptionDetails.text);
  });

  const { targetId } = await cdp('Target.createTarget', { url: 'about:blank' });
  ({ sessionId } = await cdp('Target.attachToTarget', { targetId, flatten: true }));
  if (mode === 'frames') {
    await cdp('Page.bringToFront', {});
    await cdp('Runtime.enable', {});
    const { checkFrames } = await import('./frames-browser.mjs');
    await checkFrames(cdp, url);
    assert.deepEqual(errors, []);
  } else if (mode === 'sensor-empty' || mode === 'sensor-data') {
    await cdp('Page.bringToFront', {});
    await cdp('Runtime.enable', {});
    const { checkSensor } = await import('./sensor-browser.mjs');
    await checkSensor(cdp, url, mode === 'sensor-data');
    assert.deepEqual(errors, []);
  } else if (mode === 'network-empty' || mode === 'network-data') {
    await cdp('Page.bringToFront', {});
    await cdp('Runtime.enable', {});
    const { checkNetwork } = await import('./network-browser.mjs');
    await checkNetwork(cdp, url, mode === 'network-data');
    assert.deepEqual(errors, []);
  } else {
    await cdp('Page.navigate', { url });
    while (!deadline.aborted) {
      const { result } = await cdp('Runtime.evaluate', {
        expression: `document.querySelector('#status')?.textContent === 'Dashboard terhubung' &&
                     document.querySelector('#live-rows tr') &&
                     Number(document.querySelector('#total').textContent)`,
        returnByValue: true,
      });
      if (result.value > 0) {
        console.log(result.value);
        break;
      }
      await delay(100);
    }
    assert(!deadline.aborted, 'UI belum menampilkan penerimaan saat uji beban');
  }
} finally {
  if (socket?.readyState === WebSocket.OPEN) {
    socket.send(JSON.stringify({ id: ++seq, method: 'Browser.close' }));
  }
  const stopped = await Promise.race([closed.then(() => true), delay(1500, false, { ref: false })]);
  socket?.close();
  if (!stopped && processBrowser.pid) {
    // Peluncur Brave dapat meninggalkan browser dan pipa aktif setelah proses induk berakhir.
    try {
      process.kill(-processBrowser.pid, 'SIGTERM');
    } catch (error) {
      if (error.code !== 'ESRCH') throw error;
    }
  }
  await closed;
}
