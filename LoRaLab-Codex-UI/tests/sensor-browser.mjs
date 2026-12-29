import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';

export async function checkSensor(cdp, url, withData) {
  const evaluate = async expression => {
    const { result, exceptionDetails } = await cdp('Runtime.evaluate', { expression, returnByValue: true });
    assert(!exceptionDetails, exceptionDetails?.text);
    return result.value;
  };
  const wait = async expression => {
    for (let attempt = 0; attempt < 75; attempt++) {
      if (await evaluate(expression)) return;
      await delay(100);
    }
    assert.fail('Kondisi sensor belum tercapai: ' + expression);
  };
  const resize = (width, height) => cdp('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 1, mobile: false,
  });
  const escape = () => cdp('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', windowsVirtualKeyCode: 27});
  const fits = "document.documentElement.scrollWidth <= innerWidth && document.querySelector('#sensor-filter button').getBoundingClientRect().right <= innerWidth";
  await resize(1366, 768);
  await cdp('Page.navigate', {url: url + '#sensor'});
  if (!withData) {
    await wait("document.querySelector('#sensor-status')?.textContent.includes('Belum ada sampel')");
    assert(await evaluate("document.querySelector('#sensor-csv').hidden && document.querySelectorAll('#sensor-charts circle').length === 0"));
    assert(await evaluate(fits));
    return;
  }

  await wait("document.querySelector('#sensor-rows')?.rows.length === 3");
  assert(await evaluate(fits));
  assert(await evaluate("document.querySelectorAll('#sensor-charts figure').length === 2 && document.querySelectorAll('#sensor-charts circle').length === 4 && document.querySelectorAll('#sensor-charts line').length === 0"));
  assert(await evaluate("document.querySelector('#sensor-rows').textContent.includes('Panjang harus empat byte')"));

  await evaluate("document.querySelector('#sensor-filter [name=application_id]').value='1'; document.querySelector('#sensor-filter').requestSubmit()");
  await wait("document.querySelector('#sensor-rows').rows.length === 2 && new URL(document.querySelector('#sensor-csv').href).searchParams.get('application_id') === '1'");
  await evaluate("document.querySelector('#sensor-rows tr:last-child button').focus(); document.activeElement.click()");
  await wait("document.querySelector('#sensor-dialog').open && document.querySelector('#sensor-observations').rows.length === 2");
  assert(await evaluate("document.querySelector('#sensor-detail').textContent.includes('DHT22 fixture v1') && document.querySelector('#sensor-detail').textContent.includes('FCntUp')"));
  assert(await evaluate("document.querySelector('#sensor-observations').textContent.includes('00000000000000a2')"));
  await escape();
  await wait("!document.querySelector('#sensor-dialog').open && document.activeElement === document.querySelector('#sensor-rows tr:last-child button')");

  await evaluate("document.querySelector('#sensor-rows tr:first-child button').click()");
  await wait("document.querySelector('#sensor-dialog').open && !document.querySelector('#sensor-reprocess').hidden && document.querySelector('#revision-rows').rows.length === 1");
  await evaluate("document.querySelector('#sensor-reprocess').click()");
  await wait("document.querySelector('#revision-rows').rows.length === 2 && document.querySelector('#reprocess-message').textContent.includes('Revisi baru tersimpan')");
  await escape();
  await wait("!document.querySelector('#sensor-dialog').open");
  await evaluate("document.querySelector('#theme').click()");
  assert.equal(await evaluate("document.documentElement.dataset.theme"), 'dark');
  for (const width of [390, 320]) {
    await resize(width, 844);
    assert(await evaluate(fits), 'Tampilan sensor meluap pada lebar ' + width);
  }
  await cdp('Emulation.setPageScaleFactor', {pageScaleFactor: 2});
  assert(await evaluate(fits));
  await cdp('Emulation.setPageScaleFactor', {pageScaleFactor: 1});
  await cdp('Network.enable', {});
  await cdp('Network.setBlockedURLs', {urls: [url + 'api/v1/events*']});
  await wait("document.querySelector('#sensor-status').textContent.includes('Data terakhir')");
  assert.equal(await evaluate("document.querySelector('#sensor-rows').rows.length"), 2);
  await cdp('Network.setBlockedURLs', {urls: []});
  await wait("document.querySelector('#sensor-status').textContent.includes('Snapshot')");

  await evaluate("document.querySelector('#sensor-filter [name=application_id]').value='2'; document.querySelector('#sensor-filter').requestSubmit()");
  await wait("document.querySelector('#sensor-rows').rows.length === 1 && new URL(document.querySelector('#sensor-csv').href).searchParams.get('application_id') === '2'");
  assert(await evaluate("document.querySelector('#sensor-rows').textContent.includes('-1,25')"));
  await evaluate("document.querySelector('#sensor-filter [name=from]').value='2026-12-02T10:00'; document.querySelector('#sensor-filter [name=to]').value='2026-12-02T09:00'; document.querySelector('#sensor-filter').requestSubmit()");
  await wait("document.querySelector('#sensor-status').textContent.includes('Waktu akhir')");
  assert(await evaluate("document.querySelector('#sensor-csv').hidden && document.querySelector('#sensor-rows').rows.length === 0"));

  await evaluate("location.hash = '#aplikasi'");
  await wait("document.querySelector('#application-rows').rows.length === 2");
  await evaluate("document.querySelector('#application-form [name=name]').value = '<b>Aplikasi uji</b>'; document.querySelector('#application-form').requestSubmit()");
  await wait("document.querySelector('#application-rows').rows.length === 3");
  assert(await evaluate("document.querySelector('#application-rows').textContent.includes('<b>Aplikasi uji</b>') && !document.querySelector('#application-rows b')"));
  await evaluate("location.hash = '#perangkat'");
  await wait("document.querySelector('#binding-rows').textContent.includes('DHT22 fixture v1')");
  assert(await evaluate("document.querySelector('#binding-form button').getBoundingClientRect().right <= innerWidth"));
  await evaluate("document.querySelector('#binding-rows button').click()");
  await wait("document.querySelector('#binding-dialog').open && document.querySelector('#binding-history-rows').rows.length === 2");
  await escape();
  await wait("!document.querySelector('#binding-dialog').open");
  console.log('Sensor, Aplikasi, dan Perangkat lulus');
}
