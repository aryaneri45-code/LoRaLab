import assert from 'node:assert/strict';
import { createSocket } from 'node:dgram';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { setTimeout as delay } from 'node:timers/promises';

export async function checkFrames(cdp, url) {
  const evaluate = async expression => {
    const { result, exceptionDetails } = await cdp('Runtime.evaluate', { expression, returnByValue: true });
    assert(!exceptionDetails, exceptionDetails?.text);
    return result.value;
  };
  const wait = async expression => {
    for (let i = 0; i < 40; i++) {
      if (await evaluate(expression)) return;
      await delay(100);
    }
    const diagnostic = await evaluate(`JSON.stringify({
      status: document.querySelector('#status')?.textContent,
      detail: document.querySelector('#reception-status')?.textContent,
      open: document.querySelector('#reception-dialog')?.open,
      focus: document.activeElement?.outerHTML.slice(0, 150)
    })`);
    assert.fail('Keadaan UI belum tercapai: ' + expression + ' ' + diagnostic);
  };
  const resize = (width, height) =>
    cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  const press = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      await cdp('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode: code,
        ...(type === 'keyDown' && key === 'Enter' ? { text: '\r', unmodifiedText: '\r' } : {}),
      });
    }
  };

  await resize(1366, 768);
  await cdp('Page.navigate', { url: url + '#langsung' });
  await wait("document.querySelector('#status')?.textContent === 'Dashboard terhubung' && !document.querySelector('#empty').hidden");
  const { udp_port: port } = await fetch(url + 'api').then(r => r.json());
  const fixtures = JSON.parse(await readFile(new URL('./fixtures/lorawan.json', import.meta.url)));
  const sock = createSocket('udp4');
  let sequence = 0;
  const push = async (name, crc) => {
    const bytes = Buffer.from(fixtures.find(f => f.name === name).hex.replaceAll(' ', ''), 'hex');
    const head = Buffer.from([2, ++sequence, 3, 0, 0, 0, 0, 0, 0, 0, 0, 171]);
    const body = Buffer.from(JSON.stringify({
      rxpk: [{ data: bytes.toString('base64'), size: bytes.length, stat: crc, datr: 'SF7BW125',
        freq: 922.825, rssi: -87, lsnr: 9.5 }],
    }));
    const ack = once(sock, 'message', { signal: AbortSignal.timeout(3000) });
    sock.send(Buffer.concat([head, body]), port, '127.0.0.1');
    assert.deepEqual((await ack)[0], Buffer.from([2, sequence, 3, 1]));
  };
  try {
    await push('join', -1);
    await wait("document.querySelector('#live-rows button')?.disabled === false");
    await evaluate("document.querySelector('#live-rows button').focus()");
    await press('Enter', 13);
    await wait("document.querySelector('#reception-frame').textContent.includes('Belum diperiksa')");
    assert(await evaluate("document.querySelector('#reception-radio').textContent.includes('Gagal')"));
    assert(await evaluate("document.querySelector('#reception-radio').textContent.includes('922,825')"));
    assert(await evaluate("document.querySelector('#reception-frame').textContent.includes('0102030405060708')"));
    await press('Tab', 9);
    await press('Escape', 27);
    await wait("!document.querySelector('#reception-dialog').open && document.activeElement === document.querySelector('#live-rows button')");

    await cdp('Network.enable', {});
    await cdp('Network.setBlockedURLs', { urls: [url + 'api'] });
    await wait("document.querySelector('#status').textContent.includes('terputus')");
    assert.equal(await evaluate("document.querySelector('#live-rows').rows.length"), 1);
    await push('truncated_fopts', 1);
    await push('confirmed', 1);
    await cdp('Network.setBlockedURLs', { urls: [] });
    await wait("document.querySelector('#status').textContent === 'Dashboard terhubung' && document.querySelector('#live-rows').rows.length === 3");
    await evaluate("document.querySelector('#live-rows tr:nth-child(2) button').click()");
    await wait("document.querySelector('#reception-frame').textContent.includes('FOpts lebih sedikit')");
    assert(await evaluate("document.querySelector('#reception-radio').textContent.includes('OK')"));
    await press('Escape', 27);
    await evaluate("location.hash = 'riwayat'");
    await wait("document.querySelector('#history-rows').rows.length === 4");
    await evaluate(`document.querySelector('[name=mtype]').value='JoinRequest';document.querySelector('#filters').requestSubmit()`);
    await wait("document.querySelector('#history-rows').rows.length === 1");
    await evaluate("document.querySelector('#csv-frame').click()");
    const csvUrl = await evaluate("document.querySelector('#csv').href");
    assert.match(csvUrl, /mtype=JoinRequest/);
    assert.match(csvUrl, /include_frame=1/);
    const csv = await fetch(csvUrl).then(r => r.text());
    assert.equal(csv.trim().split('\n').length, 2);
    assert.match(csv, /JoinRequest/);

    await resize(390, 844);
    await evaluate("document.querySelector('#theme').click()");
    assert.equal(await evaluate("document.documentElement.dataset.theme"), 'dark');
    await evaluate(`document.querySelector('[name=mtype]').value='';document.querySelector('[name=parse_status]').value='unavailable';document.querySelector('#filters').requestSubmit()`);
    await wait("document.querySelector('#history-rows button')?.textContent === '42'");
    await evaluate("document.querySelector('#history-rows button').click()");
    await wait("!document.querySelector('#reception-panels').hidden && document.querySelector('#reception-frame').textContent.includes('tidak tersedia untuk diurai ulang')");
    for (const [width, height] of [[390, 844], [320, 700], [683, 384]]) {
      await resize(width, height);
      await wait(`window.innerWidth === ${width} && window.innerHeight === ${height}`);
      const box = await evaluate(`({
        page: document.documentElement.scrollWidth,
        viewport: document.documentElement.clientWidth,
        dialog: document.querySelector('#reception-dialog').getBoundingClientRect().width,
        close: document.querySelector('#reception-dialog button').getBoundingClientRect().bottom
      })`);
      assert(box.page === box.viewport && box.dialog < width && box.close <= height, JSON.stringify({ width, height, ...box }));
    }
    await press('Escape', 27);
    await wait("document.activeElement === document.querySelector('#history-rows button')");
    await evaluate(`const nativeFetch=window.fetch;
      window.fetch=(url, ...args)=>url === '/api/v1/receptions/42'
        ? Promise.reject(Error('Uji koneksi')) : nativeFetch(url,...args);
      document.querySelector('#history-rows button').click()`);
    await wait("document.querySelector('#reception-status').textContent.includes('Rincian gagal dimuat')");
    assert(await evaluate("document.querySelector('#reception-panels').hidden"));
    await press('Escape', 27);
    await evaluate("window.fetch=nativeFetch");
    console.log('Rincian, filter, CSV, keyboard, dua tema, lebar sempit dan koneksi ulang lulus');
  } finally {
    sock.close();
  }
}
