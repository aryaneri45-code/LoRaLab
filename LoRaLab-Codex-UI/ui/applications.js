'use strict';

const catalogs = {
  application: { route: '/api/v1/applications', screen: 'aplikasi', page: 1, empty: 'Belum ada aplikasi.' },
  binding: { route: '/api/v1/devices', screen: 'perangkat', page: 1, empty: 'Belum ada perangkat terdaftar.' },
};
const sensor = { page: 1, filters: new URLSearchParams(), snapshot: null, request: 0 };
let editingApplication = null;
let openedEvent = null;
let openedBinding = null;
let revisionPage = 1;
let observationPage = 1;
let observationRequest = 0;
const decodeLabels = {
  decoded: 'Terbaca',
  no_fport: 'FPort kosong',
  mac_command: 'FPort 0 · Perintah MAC',
  application_profile_required: 'Menunggu profil aplikasi',
  unsupported_application_port: 'Port aplikasi belum didukung',
  fixture_unavailable: 'Fixture uji tidak tersedia',
  invalid_sensor_length: 'Panjang harus empat byte',
  humidity_out_of_range: 'RH di luar rentang 0–100%',
};

function decoderName(version) {
  return version === 1 ? 'DHT22 fixture v1' : version == null ? '—' : 'Profil v' + version;
}

function action(label, run) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'll-btn';
  button.textContent = label;
  button.onclick = run;
  return button;
}

function appendCells(table, values) {
  const row = table.insertRow();
  for (const value of values) row.insertCell().append(value ?? '—');
}

function pageLabel(id, data, empty) {
  const {page, limit, total} = data;
  byId(id + '-page').textContent = total
    ? 'Halaman ' + page + ' dari ' + Math.ceil(total / limit) + ' · ' + number(total)
    : empty;
  byId(id + '-prev').disabled = page <= 1;
  byId(id + '-next').disabled = page * limit >= total;
}

async function catalogWrite(id, button, url, method, data) {
  button.disabled = true;
  const target = byId(id + '-message');
  target.textContent = 'Menyimpan…';
  try {
    await fetchJson(url, { method, headers: {'Content-Type': 'application/json'}, body: JSON.stringify(data) });
    target.textContent = 'Perubahan tersimpan.';
    return true;
  } catch (error) {
    target.textContent = error.message;
    return false;
  } finally {
    button.disabled = false;
  }
}

function editApplication(app) {
  const form = byId('application-form');
  editingApplication = app?.application_id ?? null;
  form.elements.name.value = app?.name ?? '';
  form.querySelector('[type=submit]').textContent = app ? 'Simpan nama' : 'Buat aplikasi';
  byId('application-cancel').hidden = !app;
  if (app) form.elements.name.focus();
}

function applicationRow(app) {
  const buttons = document.createElement('div');
  buttons.className = 'll-row';
  buttons.append(action('Ubah nama', () => editApplication(app)));
  if (app.archived_at == null) {
    buttons.append(action('Arsipkan', async event => {
      if (!confirm('Arsipkan aplikasi ini dan akhiri binding aktifnya?')) return;
      if (await catalogWrite('application', event.target, catalogs.application.route + '/' + app.application_id,
        'PATCH', {archived: true})) loadCatalog('application');
    }));
  }
  return [app.application_id, app.name, app.archived_at == null ? 'Aktif' : 'Diarsipkan', buttons];
}

function bindingRow(device) {
  const buttons = document.createElement('div');
  buttons.className = 'll-row';
  buttons.append(action('Riwayat', event => openBindingHistory(event.currentTarget, device.device_id)));
  if (!device.archived) buttons.append(action('Atur binding', () => {
    const form = byId('binding-form');
    form.elements.device.value = device.device_id;
    form.elements.application.value = device.application_id ?? '';
    const fixtureOption = form.elements.decoder.options[1];
    form.elements.decoder.value = device.profile_version && !fixtureOption.disabled ? String(device.profile_version) : '';
    form.elements.retain_fixture.checked = device.retain_fixture === true;
    syncRetention();
    form.elements.application.focus();
  }));
  if (device.application_id != null) buttons.append(action('Akhiri binding', async event => {
    if (await catalogWrite('binding', event.target, catalogs.binding.route + '/' + device.device_id + '/bindings',
      'PATCH', {application_id: null})) loadCatalog('binding');
  }));
  return [device.device_id, device.archived ? 'Diarsipkan' : 'Aktif', device.application_id, decoderName(device.profile_version), buttons];
}

async function loadCatalog(id) {
  const view = catalogs[id];
  const request = view.request = (view.request ?? 0) + 1;
  try {
    const [data, settings] = await Promise.all([
      fetchJson(view.route + '?page=' + view.page),
      id === 'binding' ? fetchJson('/api/v1/settings') : null,
    ]);
    if (request !== view.request || active !== view.screen) return;
    if (settings) {
      const select = byId('binding-form').elements.decoder;
      select.options[1].disabled = settings.mode !== 'local-test';
      if (select.options[1].disabled) select.value = '';
      syncRetention();
    }
    pageLabel(id, data, view.empty);
    view.updated = localTime(Date.now());
    const signature = JSON.stringify(data);
    if (view.signature === signature) return;
    view.signature = signature;
    const rows = byId(id + '-rows');
    const hadFocus = rows.contains(document.activeElement);
    rows.replaceChildren();
    for (const item of data.items) appendCells(rows, id === 'application' ? applicationRow(item) : bindingRow(item));
    if (hadFocus) rows.closest('[tabindex]').focus({preventScroll: true});
  } catch (error) {
    if (request === view.request && active === view.screen) {
      byId(id + '-page').textContent = (view.updated ? 'Data terakhir ' + view.updated + ' · ' : '') + error.message;
    }
  }
}

function syncRetention() {
  const form = byId('binding-form');
  const enabled = form.elements.decoder.value === '1' && !form.elements.decoder.options[1].disabled;
  byId('fixture-retention').hidden = !enabled;
  form.elements.retain_fixture.disabled = !enabled;
  if (!enabled) form.elements.retain_fixture.checked = false;
}

function openBindingHistory(opener, device) {
  openedBinding = {opener, device, page: 1, request: 0};
  byId('binding-title').textContent = 'Riwayat binding ' + device;
  byId('binding-history-rows').replaceChildren();
  byId('binding-history-page').textContent = 'Memuat periode binding…';
  byId('binding-history-prev').disabled = byId('binding-history-next').disabled = true;
  byId('binding-dialog').showModal();
  loadBindingHistory();
}

async function loadBindingHistory() {
  const view = openedBinding;
  const request = ++view.request;
  try {
    const data = await fetchJson(catalogs.binding.route + '/' + view.device + '/bindings?page=' + view.page);
    if (openedBinding !== view || request !== view.request) return;
    const rows = byId('binding-history-rows');
    rows.replaceChildren();
    for (const item of data.items) {
      appendCells(rows, [item.application_id, localTime(item.valid_from),
        item.valid_to == null ? 'Aktif' : localTime(item.valid_to), decoderName(item.profile_version)]);
    }
    pageLabel('binding-history', data, 'Belum ada binding.');
  } catch (error) {
    if (openedBinding === view && request === view.request) byId('binding-history-page').textContent = error.message;
  }
}

function resetSensor() {
  sensor.snapshot = null;
  sensor.page = 1;
  sensor.signature = null;
  sensor.updated = null;
  byId('sensor-rows').replaceChildren();
  byId('sensor-charts').replaceChildren();
  byId('sensor-csv').hidden = true;
  byId('sensor-prev').disabled = byId('sensor-next').disabled = true;
  byId('sensor-page').textContent = '';
  byId('sensor-status').textContent = 'Memuat data sensor…';
  loadSensor();
}

function drawSensor(items) {
  const series = [...items].reverse().map((item, bucket) => ({
    bucket, time: item.received_at, group: item.application_id + '/' + item.device_id,
    temperature_c: item.temperature_c, humidity_pct: item.humidity_pct,
    n_temperature_c: 1, n_humidity_pct: 1,
  }));
  byId('sensor-charts').replaceChildren(
    lineChart(series, 'temperature_c', 'Suhu', '°C', 0, 1),
    lineChart(series, 'humidity_pct', 'Kelembapan', '% RH', 0, 1),
  );
}

async function loadSensor() {
  const request = ++sensor.request;
  const query = new URLSearchParams(sensor.filters);
  if (sensor.snapshot != null) query.set('snapshot_id', sensor.snapshot);
  query.set('page', sensor.page);
  try {
    const data = await fetchJson('/api/v1/events?' + query);
    if (request !== sensor.request || active !== 'sensor') return;
    sensor.snapshot = data.snapshot_id;
    sensor.updated = localTime(Date.now());
    pageLabel('sensor', data, 'Belum ada event untuk filter ini.');
    byId('sensor-status').textContent = data.total
      ? 'Snapshot ' + data.snapshot_id + ' · Grafik untuk halaman ini'
      : 'Belum ada sampel untuk ditampilkan.';
    query.delete('page');
    query.set('snapshot_id', data.snapshot_id);
    byId('sensor-csv').href = '/api/v1/events.csv?' + query;
    byId('sensor-csv').hidden = !data.total;
    const signature = JSON.stringify(data);
    if (signature === sensor.signature) return;
    sensor.signature = signature;
    const rows = byId('sensor-rows');
    const hadFocus = rows.contains(document.activeElement);
    rows.replaceChildren();
    for (const item of data.items) {
      const button = action(String(item.event_id), event => openSensor(event.currentTarget, item));
      button.setAttribute('aria-label', 'Rincian event ' + item.event_id);
      appendCells(rows, [button, localTime(item.received_at), item.application_id, item.device_id,
        number(item.temperature_c), number(item.humidity_pct), decoderName(item.profile_version),
        decodeLabels[item.reason ?? item.decode_status] ?? item.decode_status]);
    }
    if (hadFocus) rows.closest('[tabindex]').focus({preventScroll: true});
    drawSensor(data.items);
  } catch (error) {
    if (request === sensor.request && active === 'sensor') {
      byId('sensor-status').textContent = (sensor.updated ? 'Data terakhir ' + sensor.updated + ' · ' : '') + error.message;
    }
  }
}

function openSensor(button, item) {
  openedEvent = {id: item.event_id, opener: button, snapshot: sensor.snapshot};
  observationPage = revisionPage = 1;
  const dialog = byId('sensor-dialog');
  byId('sensor-title').textContent = 'Event ' + item.event_id;
  byId('sensor-detail').replaceChildren();
  byId('revision-rows').replaceChildren();
  byId('reprocess-message').textContent = '';
  byId('sensor-reprocess').hidden = true;
  byId('revision-prev').disabled = byId('revision-next').disabled = true;
  byId('revision-page').textContent = '';
  byId('sensor-observations').replaceChildren();
  byId('observations-prev').disabled = byId('observations-next').disabled = true;
  byId('observations-page').textContent = '';
  dialog.showModal();
  loadEvent();
}

async function loadEvent() {
  const request = ++observationRequest;
  const target = byId('sensor-detail-message');
  target.textContent = 'Memuat rincian…';
  try {
    const query = new URLSearchParams({page: observationPage});
    if (openedEvent.snapshot != null) query.set('snapshot_id', openedEvent.snapshot);
    const data = await fetchJson('/api/v1/events/' + openedEvent.id + '?' + query);
    if (request !== observationRequest || !byId('sensor-dialog').open) return;
    details('sensor-detail', [
      ['Sumber', networkSource(data.source)], ['Waktu lokal', localTime(data.received_at)],
      ['Aplikasi', data.application_id], ['DevEUI', data.device_id], ['Sesi', data.session_id],
      ['Frame logis', data.logical_frame_id], ['FCntUp', data.fcnt], ['FPort', data.fport],
      ['Decoder', decoderName(data.profile_version)], ['Revisi hasil', data.revision],
      ['Byte sensor', data.sensor_bytes], ['Suhu', data.temperature_c == null ? null : number(data.temperature_c) + ' °C'],
      ['Kelembapan', data.humidity_pct == null ? null : number(data.humidity_pct) + ' % RH'],
      ['Status', decodeLabels[data.reason ?? data.decode_status] ?? data.decode_status],
    ]);
    const rows = byId('sensor-observations');
    rows.replaceChildren();
    for (const obs of data.observations.items) {
      appendCells(rows, [receptionLink(obs.reception_id), obs.gateway_eui, localTime(obs.received_at), networkSource(obs.source)]);
    }
    pageLabel('observations', data.observations, 'Belum ada observasi radio.');
    openedEvent.snapshot = data.snapshot_id;
    openedEvent.revision = data.revision;
    byId('sensor-reprocess').hidden = data.reprocess_status !== 'available';
    byId('reprocess-message').textContent = ({
      fixture_unavailable: 'Byte asal yang sah tidak tersedia untuk pemrosesan ulang.',
      local_test_required: 'Pemrosesan ulang memerlukan mode uji lokal.',
    })[data.reprocess_status] ?? '';
    target.textContent = '';
    await loadRevisions();
  } catch (error) {
    if (request === observationRequest) target.textContent = error.message;
  }
}

async function loadRevisions() {
  const view = openedEvent;
  const request = view.revisionRequest = (view.revisionRequest ?? 0) + 1;
  const query = new URLSearchParams({page: revisionPage, limit: 10, snapshot_id: view.snapshot});
  try {
    const data = await fetchJson('/api/v1/events/' + view.id + '/revisions?' + query);
    if (openedEvent !== view || request !== view.revisionRequest) return;
    const rows = byId('revision-rows');
    rows.replaceChildren();
    for (const item of data.items) {
      appendCells(rows, [item.revision, decoderName(item.profile_version), localTime(item.processed_at),
        number(item.temperature_c), number(item.humidity_pct), decodeLabels[item.reason ?? item.decode_status] ?? item.decode_status]);
    }
    pageLabel('revision', data, 'Belum ada revisi.');
  } catch (error) {
    if (openedEvent === view && request === view.revisionRequest) byId('revision-page').textContent = error.message;
  }
}

async function reprocessSensor(event) {
  const view = openedEvent;
  const button = event.currentTarget;
  const target = byId('reprocess-message');
  button.disabled = true;
  target.textContent = 'Memproses fixture…';
  try {
    await fetchJson('/api/v1/events/' + view.id + '/reprocess', {
      method: 'POST', headers: {'Content-Type': 'application/json'},
      body: JSON.stringify({expected_revision: view.revision}),
    });
    sensor.snapshot = null;
    if (active === 'sensor') loadSensor();
    if (openedEvent !== view) return;
    view.snapshot = null;
    revisionPage = 1;
    await loadEvent();
    if (openedEvent === view) target.textContent = 'Revisi baru tersimpan.';
  } catch (error) {
    if (openedEvent === view) target.textContent = error.message;
  } finally {
    button.disabled = false;
  }
}

function initApplications() {
  byId('application-form').onsubmit = async event => {
    event.preventDefault();
    const form = event.currentTarget;
    const url = catalogs.application.route + (editingApplication == null ? '' : '/' + editingApplication);
    const method = editingApplication == null ? 'POST' : 'PATCH';
    if (await catalogWrite('application', event.submitter ?? form.querySelector('button'), url, method, {name: form.elements.name.value})) {
      editApplication(null);
      loadCatalog('application');
    }
  };
  byId('application-cancel').onclick = () => editApplication(null);
  byId('binding-form').elements.decoder.onchange = syncRetention;
  byId('sensor-reprocess').onclick = reprocessSensor;
  byId('binding-form').onsubmit = async event => {
    event.preventDefault();
    const form = event.currentTarget;
    const url = catalogs.binding.route + '/' + form.elements.device.value + '/bindings';
    const data = {application_id: Number(form.elements.application.value), profile_version: Number(form.elements.decoder.value) || null, retain_fixture: form.elements.retain_fixture.checked};
    if (await catalogWrite('binding', event.submitter ?? form.querySelector('button'), url, 'PATCH', data)) loadCatalog('binding');
  };
  byId('sensor-filter').onsubmit = event => {
    event.preventDefault();
    const filters = new URLSearchParams();
    for (const [name, value] of new FormData(event.currentTarget)) {
      if (value) filters.set(name, ['from', 'to'].includes(name) ? new Date(value).getTime() : value);
    }
    sensor.filters = filters;
    resetSensor();
  };
  byId('sensor-refresh').onclick = resetSensor;
  for (const [suffix, delta] of [['prev', -1], ['next', 1]]) {
    for (const [id, view] of Object.entries(catalogs)) {
      byId(id + '-' + suffix).onclick = () => { view.page += delta; loadCatalog(id); };
    }
    byId('sensor-' + suffix).onclick = () => { sensor.page += delta; loadSensor(); };
    byId('observations-' + suffix).onclick = () => { observationPage += delta; loadEvent(); };
    byId('revision-' + suffix).onclick = () => { revisionPage += delta; loadRevisions(); };
    byId('binding-history-' + suffix).onclick = () => { openedBinding.page += delta; loadBindingHistory(); };
  }
  byId('binding-dialog').addEventListener('close', () => {
    const opener = openedBinding?.opener;
    (opener?.isConnected ? opener : byId('binding-rows').closest('[tabindex]')).focus();
    openedBinding = null;
  });
  byId('sensor-dialog').addEventListener('close', () => {
    observationRequest++;
    const opener = openedEvent?.opener;
    (opener?.isConnected ? opener : byId('sensor-rows').closest('[tabindex]')).focus();
    openedEvent = null;
  });
}
