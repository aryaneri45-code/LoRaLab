import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';

export async function checkNetwork(cdp, url, withData) {
  const evaluate = async expression => {
    const { result, exceptionDetails } = await cdp('Runtime.evaluate', { expression, returnByValue: true });
    assert(!exceptionDetails, exceptionDetails?.text);
    return result.value;
  };
  const wait = async expression => {
    for (let attempt = 0; attempt < 65; attempt++) {
      if (await evaluate(expression)) return;
      await delay(100);
    }
    assert.fail('Kondisi konsol jaringan belum tercapai: ' + expression);
  };
  const resize = (width, height) =>
    cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  const key = async (name, code, shift = false) => {
    for (const type of ['keyDown','keyUp']) {
      await cdp('Input.dispatchKeyEvent', { type, key: name, windowsVirtualKeyCode: code,
        ...(shift ? { modifiers: 8 } : {}), ...(type === 'keyDown' && name === 'Enter' ? { text: '\r' } : {}) });
    }
  };
  const fits = "document.documentElement.scrollWidth <= innerWidth && document.querySelector('#network-filter button').getBoundingClientRect().right <= innerWidth";
  await resize(1366,768);
  await cdp('Page.navigate', { url: url + '#jaringan' });
  await wait("document.querySelector('#network-mode')?.textContent === 'Simulasi jaringan' && document.querySelector('#network-status')?.hidden");
  assert(await evaluate(fits));
  assert(await evaluate("document.querySelector('#network-profile').textContent.includes('AS923-1')"));
  assert(await evaluate("document.querySelector('#network-devices').textContent.includes('0102030405060708')"));
  if (withData) {
    assert(await evaluate("document.querySelector('#network-uplinks').textContent.includes('Observasi ganda')"));
    assert(await evaluate("document.querySelector('#network-sessions').textContent.includes('Terbukti lewat uplink')"));
    assert(await evaluate("document.querySelector('#network-attempts').textContent.includes('TOO_LATE')"));
    assert(await evaluate("document.querySelector('#network-attempts').textContent.includes('RX2')"));
  } else {
    assert(await evaluate("document.querySelector('#network-joins').textContent.includes('Belum ada JoinRequest')"));
    assert(await evaluate("document.querySelector('#network-sessions').textContent.includes('Belum ada sesi')"));
  }
  await evaluate("document.querySelector('#theme').focus()");
  await key('Enter',13);
  assert.equal(await evaluate("document.documentElement.dataset.theme"),'dark');
  for (const width of [390,320,683]) {
    await resize(width,844);
    assert(await evaluate(fits), 'Konsol meluap pada lebar ' + width);
  }
  await cdp('Emulation.setPageScaleFactor', { pageScaleFactor: 2 });
  assert(await evaluate(fits));
  await cdp('Emulation.setPageScaleFactor', { pageScaleFactor: 1 });
  await resize(390,844);
  await evaluate("document.querySelector('#menu').focus()");
  await key('Enter',13);
  assert(await evaluate("document.querySelector('#navigation').classList.contains('open')"));
  await key('Escape',27);
  assert(await evaluate("document.activeElement.id === 'menu' && !document.querySelector('#navigation').classList.contains('open')"));
  if (withData) {
    await evaluate("document.querySelector('#network-uplinks button').focus()");
    await key('Enter',13);
    await wait("document.querySelector('#reception-dialog').open && !document.querySelector('#reception-panels').hidden");
    await key('Tab',9);
    await key('Tab',9,true);
    await key('Escape',27);
    await wait("!document.querySelector('#reception-dialog').open && document.activeElement === document.querySelector('#network-uplinks button')");
  }
  await cdp('Network.enable', {});
  await cdp('Network.setBlockedURLs', { urls: [url + 'api/v1/network*',url + 'api'] });
  await wait("document.querySelector('#network-status').textContent.includes('Data terakhir') && document.querySelector('#status').textContent.includes('terputus')");
  assert(await evaluate("document.querySelector('#network-devices').textContent.includes('0102030405060708')"));
  await cdp('Network.setBlockedURLs', { urls: [] });
  await evaluate("document.querySelector('#network-filter [name=device]').value='0102030405060708'; document.querySelector('#network-filter').requestSubmit()");
  await wait("document.querySelector('#network-status').hidden && document.querySelector('#status').textContent === 'Dashboard terhubung' && document.querySelector('#network-devices').rows.length === 1");
  console.log(withData ? 'Konsol dengan data lulus' : 'Konsol kosong lulus');
}
