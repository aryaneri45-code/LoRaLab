'use strict';
const byId = id => document.getElementById(id);
const number = value => value == null ? '—' : value.toLocaleString('id-ID',{maximumFractionDigits:2});
const localTime = value => new Date(value).toLocaleString('id-ID');
async function fetchJson(url, options) {
  const res = await fetch(url, options);
  if (!res.ok) throw Error((await res.json()).message || 'Permintaan gagal');
  return res.json();
}
let active, pageNumber=1, snapshotId=null, applied=new URLSearchParams(), revision=0;
let exportQuery=null;
const menu=byId('menu'), nav=byId('navigation');
function toggleMenu(open) { nav.classList.toggle('open',open);menu.setAttribute('aria-expanded',String(open)); }
menu.onclick=()=>toggleMenu(!nav.classList.contains('open'));
document.addEventListener('keydown',e=>{if(e.key==='Escape' && nav.classList.contains('open')){toggleMenu(false);menu.focus();}});
function theme(dark) {
  document.documentElement.dataset.theme=dark?'dark':'light';
  byId('theme').textContent=dark?'Tema terang':'Tema gelap';
}
theme(localStorage.getItem('loralab.theme')==='dark');
byId('theme').onclick=()=>{theme(document.documentElement.dataset.theme!=='dark');localStorage.setItem('loralab.theme',document.documentElement.dataset.theme);};
function navigate(focus) {
  const links=[...nav.querySelectorAll('a')];
  const current=links.find(a=>a.hash===location.hash)??links[0];
  active=current.hash.slice(1);
  revision++;
  for(const a of links) {if(a===current)a.setAttribute('aria-current','page');else a.removeAttribute('aria-current');}
  for(const section of document.querySelectorAll('[data-pages]')) section.hidden=!section.dataset.pages.split(' ').includes(active);
  byId('screen').textContent=current.textContent;toggleMenu(false);if(focus)byId('screen').focus();
  refresh();
}
window.addEventListener('hashchange',()=>navigate(true));
function lineChart(series,key,label,unit,start,span) {
  const figure=document.createElement('figure'),caption=document.createElement('figcaption'),summary=document.createElement('small');
  const valid=series.filter(p=>p[key]!=null);
  const count=valid.reduce((n,p)=>n+p['n_'+key],0);
  caption.textContent=label+' ('+unit+')';figure.append(caption);
  if(!count){summary.textContent='Belum ada nilai · N = 0';figure.append(summary);return figure;}
  const values=valid.map(p=>p[key]),lo=Math.min(...values),hi=Math.max(...values);
  const make=tag=>document.createElementNS('http://www.w3.org/2000/svg',tag);
  const svg=make('svg');svg.setAttribute('viewBox','0 0 320 100');svg.setAttribute('role','img');svg.setAttribute('aria-label',label+' antara '+number(lo)+' dan '+number(hi)+' '+unit);
  let prev=null;const last=series.at(-1).bucket;
  const time=p=>p.time??(start+p.bucket*span);
  const firstTime=series[0].time??start,lastTime=time(series.at(-1));
  for(const p of series){
    if(p[key]==null){prev=null;continue;}
    const x=6+308*(lastTime>firstTime?(time(p)-firstTime)/(lastTime-firstTime):p.bucket/Math.max(last,1)),y=hi===lo?50:90-80*(p[key]-lo)/(hi-lo);
    if(prev && prev.bucket===p.bucket-1 && prev.group===p.group){
      const line=make('line');for(const [k,v] of Object.entries({x1:prev.x,y1:prev.y,x2:x,y2:y,stroke:'currentColor','stroke-width':2}))line.setAttribute(k,v);svg.append(line);
    }
    const point=make('circle');point.setAttribute('cx',x);point.setAttribute('cy',y);point.setAttribute('r',3);point.setAttribute('fill','currentColor');
    const title=make('title');title.textContent=localTime(time(p))+' · '+number(p[key])+' '+unit;point.append(title);svg.append(point);
    prev={bucket:p.bucket,x,y,group:p.group};
  }
  summary.textContent=number(lo)+' sampai '+number(hi)+' '+unit+' · N = '+count+' · '+localTime(firstTime)+' – '+localTime(lastTime);
  figure.append(svg,summary);return figure;
}
function drawAnalytics(a) {
  byId('charts').replaceChildren(...[['rssi','RSSI','dBm'],['snr','SNR','dB']].map(([k,l,u])=>lineChart(a.series,k,l,u,a.start_ms,a.bucket_ms)));
  byId('sample-count').textContent=number(a.total)+' penerimaan';
  const bars=a.sf.map(group=>{
    const div=document.createElement('div'),label=document.createElement('span'),count=document.createElement('span'),bar=document.createElement('meter');
    label.textContent=group.sf==null?'SF kosong':'SF'+group.sf;count.textContent=number(group.n);bar.max=a.total;bar.value=group.n;bar.setAttribute('aria-label',label.textContent);div.append(label,bar,count);return div;
  });
  byId('sf-chart').replaceChildren(...bars);if(!bars.length)byId('sf-chart').textContent='Belum ada penerimaan.';
}
async function historyView(){
  const request=++revision, q=new URLSearchParams(applied);
  if(snapshotId!=null)q.set('snapshot_id',snapshotId);
  q.set('page',pageNumber);
  const page=await fetchJson('/api/v1/receptions?'+q);
  q.set('snapshot_id',page.snapshot_id);
  const a=await fetchJson('/api/v1/analytics?'+q);
  if(request!==revision)return;
  snapshotId=page.snapshot_id;
  const frag=document.createDocumentFragment();
  for(const r of page.items){
    const tr=document.createElement('tr');
    const button=document.createElement('button');
    button.className='ll-btn';
    button.type='button';
    button.id='reception-'+r.id;
    button.textContent=r.id;
    button.setAttribute('aria-label','Rincian penerimaan '+r.id);
    button.onclick=()=>showReception(button,'Penerimaan '+r.id,()=>fetchJson('/api/v1/receptions/'+r.id));
    tr.insertCell().append(button);
    for(const v of [localTime(r.received_at_ms),r.gateway_name??r.eui,r.source,number(r.freq_hz==null?null:r.freq_hz/1e6),r.datr,number(r.rssi_dbm),number(r.snr_db),r.crc,r.size_bytes])tr.insertCell().textContent=v??'—';
    frag.append(tr);
  }
  byId('history-rows').replaceChildren(frag);drawAnalytics(a);
  byId('page').textContent=page.total?'Halaman '+page.page+' dari '+Math.ceil(page.total/page.limit):'Tidak ada penerimaan';
  byId('prev').disabled=page.page<=1;byId('next').disabled=page.page*page.limit>=page.total;
  byId('history-status').textContent='Snapshot '+page.snapshot_id+' · '+number(page.total)+' penerimaan sesuai filter';
  q.delete('page');
  exportQuery=q;
  updateExport();
  byId('csv').hidden=false;
}
function updateExport(){
  if(!exportQuery)return;
  const q=new URLSearchParams(exportQuery);
  if(byId('csv-frame').checked)q.set('include_frame','1');
  byId('csv').href='/api/v1/receptions.csv?'+q;
}
byId('csv-frame').onchange=updateExport;
byId('filters').onsubmit=e=>{
  e.preventDefault();const params=new URLSearchParams();
  for(const [k,v] of new FormData(e.target)){if(v)params.set(k,['from','to'].includes(k)?new Date(v).getTime():v);}
  applied=params;pageNumber=1;snapshotId=null;refresh();
};
byId('prev').onclick=()=>{pageNumber--;refresh();};byId('next').onclick=()=>{pageNumber++;refresh();};
function details(id,rows){
  const frag=document.createDocumentFragment();
  for(const [label,value] of rows){const term=document.createElement('dt'),def=document.createElement('dd');term.textContent=label;def.textContent=value??'—';frag.append(term,def);}
  byId(id).replaceChildren(frag);
}
const parserLabel={
  ok:'Struktur terbaca',malformed:'Struktur rusak',unsupported:'Belum didukung',unavailable:'Tidak tersedia',
};
const parserReason={
  payload_unavailable:'Riwayat sebelum parser hanya menyimpan metadata radio. Byte frame tidak tersedia untuk diurai ulang.',
  empty_payload:'Muatan kosong.',
  payload_too_long:'Muatan melebihi batas parser.',
  truncated_frame:'Frame terlalu pendek.',
  unsupported_major:'Major belum didukung.',
  invalid_join_length:'Panjang JoinRequest harus 23 byte.',
  truncated_fhdr:'Header frame data terpotong.',
  truncated_fopts:'Oktet FOpts lebih sedikit dari panjang yang dinyatakan.',
  fport_zero_with_fopts:'FPort 0 ditemukan bersama FOpts.',
  unsupported_mtype:'Jenis frame belum didukung.',
};
const dialog=byId('reception-dialog'), detailStatus=byId('reception-status'), panels=byId('reception-panels');
let detailRequest=0, detailTrigger;
dialog.addEventListener('close',()=>{
  if(dialog.open)return;
  detailRequest++;
  const fallback=active==='riwayat'?'history-title':'live-title';
  (byId(detailTrigger)??byId(fallback)).focus({preventScroll:true});
});
async function showReception(trigger,title,load){
  const request=++detailRequest;
  detailTrigger=trigger.id;
  byId('reception-title').textContent=title;
  detailStatus.textContent='Memuat rincian…';
  detailStatus.hidden=false;
  panels.hidden=true;
  if(!dialog.open)dialog.showModal();
  try{
    const r=await load();
    if(!dialog.open || request!==detailRequest)return;
    details('reception-radio',[
      ['Diterima (waktu lokal)',localTime(r.received_at_ms)],['Gateway EUI',r.eui],
      ['Frekuensi (MHz)',r.freq_hz==null?null:(r.freq_hz/1e6).toLocaleString('id-ID',{maximumFractionDigits:6})],
      ['Data rate',r.datr],['RSSI (dBm)',number(r.rssi_dbm)],['SNR (dB)',number(r.snr_db)],
      ['CRC radio',({'1':'OK','-1':'Gagal','0':'Tanpa CRC'})[r.crc]??'Tidak diketahui'],
      ['Ukuran (byte)',r.size_bytes],
    ]);
    const f=r.frame;
    const fields=[
      ['Status parser',parserLabel[f.parse_status]],['Jenis frame',f.mtype],['Major',f.major],
    ];
    if(f.mtype==='JoinRequest' && f.major===0){
      fields.push(['JoinEUI',f.join_eui],['DevEUI',f.dev_eui],['DevNonce',f.dev_nonce]);
    }else if(['UnconfirmedDataUp','ConfirmedDataUp'].includes(f.mtype) && f.major===0){
      fields.push(['DevAddr',f.dev_addr],['FCtrl',f.fctrl],['FCnt16',f.fcnt16],
        ['Panjang FOpts',f.fopts_len],['FPort',f.fport]);
    }
    fields.push(['MIC',f.mic_status==='not_checked'?'Belum diperiksa':'Tidak tersedia']);
    if(f.parser_version)fields.push(['Versi parser',f.parser_version]);
    if(f.reason)fields.push(['Keterangan',parserReason[f.reason]??f.reason]);
    details('reception-frame',fields);
    detailStatus.hidden=true;
    panels.hidden=false;
  }catch(error){
    if(dialog.open && request===detailRequest)detailStatus.textContent='Rincian gagal dimuat. '+error.message;
  }
}
async function systemView(){
  const s=await fetchJson('/api/v1/system');
  byId('storage').textContent=number(s.saved)+' tersimpan · '+number(s.pending)+' dalam antrean · '+number(s.lost)+' penerimaan hilang · '+number(s.lost_contacts)+' kontak gagal disimpan';
  details('health',[['Uptime (detik)',number(s.uptime_s)],['CPU proses (% satu inti)',number(s.cpu_percent)],['Interval CPU (detik)',number(s.cpu_percent==null?null:s.cpu_interval_s)],['RAM RSS (MiB)',number(s.rss_mib)],['Database + WAL (byte)',number(s.db_bytes)],['ACK dikirim',number(s.ack)],['Penerimaan radio',number(s.accepted)],['Datagram ditolak',number(s.rejected)],['Entri rxpk ditolak',number(s.rxpk_rejected)],['Penerimaan gagal ditulis',number(s.failed)],['Penerimaan terbuang saat antre',number(s.queue_dropped)],['Keterangan metrik',s.metric_note]]);
  byId('health').dataset.updated=localTime(Date.now());
  updateStatus('health');
}
async function settingsView(){
  const s=await fetchJson('/api/v1/settings');
  details('settings',[['Mode',networkModes[s.mode]??s.mode],['HTTP',s.http],['UDP',s.udp],['Database',s.database],['Berkas konfigurasi',s.config_file],['Ambang offline (detik)',number(s.offline_seconds)],['Kapasitas antrean datagram',number(s.queue_capacity)]]);
  byId('settings').dataset.updated=localTime(Date.now());
  updateStatus('settings');
}
const networkModes={monitor:'Monitor', 'local-test':'Simulasi jaringan', radio:'Radio aktif · Eksperimental'};
const networkLabels={
  scheduled:'Terjadwal', unknown_device:'Identitas tidak dikenal', archived_device:'Perangkat diarsipkan',
  invalid_mic:'MIC tidak valid', stale_dev_nonce:'DevNonce usang', join_nonce_exhausted:'JoinNonce habis',
  sent:'Dikirim ke gateway', queued:'TX_ACK diterima · masuk antrean gateway', gateway_rejected:'Ditolak gateway',
  ack_timeout:'TX_ACK melewati tenggat', interrupted:'Terputus saat restart', failed:'Gagal',
  pending:'Menunggu uplink sah', active:'Terbukti lewat uplink', retired:'Dipensiunkan',
  no_session:'Sesi belum memenuhi syarat', counter_outside_window:'FCnt di luar batas profil',
  accepted:'MIC sah · frame baru', duplicate_observation:'Observasi ganda', confirmed_retransmission:'Pengulangan terkonfirmasi',
  counter_already_seen:'FCnt sudah dipakai', session_ambiguous:'Sesi ambigu', unsupported_mac:'Opsi MAC di luar profil',
  invalid_radio_metadata:'Metadata radio di luar profil', route_missing:'Rute PULL_DATA tidak tersedia',
  deadline_missed:'Jendela RX terlewat', route_disabled:'Rute dinonaktifkan', send_failed:'Pengiriman UDP gagal',
  tx_ack_missing:'Belum ada TX_ACK', process_restart:'Server dimulai ulang', decision_superseded:'Keputusan sudah berubah',
  counter_state_inconsistent:'FCnt tidak konsisten', down_counter_exhausted:'FCntDown habis', superseded:'Digantikan sesi baru',
  malformed:'Struktur rusak', invalid_radio_crc:'CRC tidak sah', downlink_queue_full:'Antrean downlink penuh',
};
let networkFilter='', networkRequest=0, networkUpdated=null, networkSnapshot=null;
const networkTime=value=>value==null?null:localTime(value);
const networkSource=s=>({simulator:'Simulasi',external:'Eksternal',replay:'Rekaman'})[s]??s;
function networkDecision(status,reason) {
  return [networkLabels[status]??status,
    reason&&reason!=='NONE'?(networkLabels[reason]??reason):null].filter(Boolean).join(' · ');
}

function receptionLink(id) {
  const button=document.createElement('button');
  button.className='ll-btn';
  button.type='button';
  button.dataset.reception=id;
  button.textContent=id;
  button.setAttribute('aria-label','Rincian penerimaan '+id);
  button.onclick=()=>showReception(button,'Penerimaan '+id,()=>fetchJson('/api/v1/receptions/'+id));
  return button;
}
function networkRows(section, items, columns, map, empty) {
  const target=byId('network-'+section);
  const focused=target.contains(document.activeElement)?document.activeElement.dataset.reception:null;
  target.replaceChildren();
  if(!items.length){
    const cell=target.insertRow().insertCell();
    cell.colSpan=columns;
    cell.textContent=empty;
  }
  for(const item of items){
    const row=target.insertRow();
    for(const value of map(item))row.insertCell().append(value??'—');
  }
  if(focused)([...target.querySelectorAll('button')].find(button=>button.dataset.reception===focused)
    ??target.closest('[tabindex]')).focus({preventScroll:true});
}
async function networkView() {
  const request=++networkRequest;
  const status=byId('network-status');
  try {
    const query=networkFilter?'?'+new URLSearchParams({device:networkFilter}):'';
    const data=await fetchJson('/api/v1/network'+query);
    if(request!==networkRequest || active!=='jaringan')return;
    networkUpdated=localTime(Date.now());
    status.hidden=true;
    const snapshot=JSON.stringify(data);
    if(snapshot===networkSnapshot)return;
    networkSnapshot=snapshot;
    const p=data.profile;
    details('network-profile',[['Mode',networkModes[data.mode]],
      ['Profil tersimpan',p?.id],['MAC dan regional',p?[p.mac,p.regional_revision,p.variant].join(' · '):null],
      ['Kanal uplink (MHz)',p?.channels_hz.map(hz=>number(hz/1e6)).join(' / ')]]);
    networkRows('devices',data.devices,4,d=>[d.dev_eui,d.join_eui,d.dev_addr,d.archived?'Diarsipkan':'Aktif'],'Belum ada perangkat terdaftar.');
    networkRows('joins',data.joins,7,j=>[receptionLink(j.reception_id),networkTime(j.at),j.dev_eui,j.dev_nonce,j.session_id,
      networkDecision(j.status,j.reason),networkSource(j.source)],'Belum ada JoinRequest.');
    networkRows('attempts',data.attempts,11,a=>[a.id,a.session_id,a.frame_id,receptionLink(a.reception_id),a.gateway_eui,
      a.kind==='join_accept'?'JoinAccept':'ACK uplink',a.window==null?null:'RX'+a.window,networkTime(a.target_at),networkTime(a.ack_at),
      networkDecision(a.status,a.reason),networkSource(a.source)],'Belum ada upaya downlink.');
    networkRows('sessions',data.sessions,7,s=>[s.id,s.dev_eui,s.dev_addr,networkTime(s.created_at),networkTime(s.activated_at),
      s.fcnt_up,networkDecision(s.state,s.reason)],'Belum ada sesi perangkat.');
    networkRows('uplinks',data.uplinks,9,u=>[receptionLink(u.reception_id),networkTime(u.at),u.gateway_eui,u.dev_addr,u.session_id,
      u.frame_id,u.fcnt_up,networkDecision(u.status,u.reason),networkSource(u.source)],'Belum ada keputusan uplink.');
  }catch(error){
    if(request!==networkRequest || active!=='jaringan')return;
    status.hidden=false;
    status.textContent=(networkUpdated?'Data terakhir '+networkUpdated:'Data belum tersedia')+' · '+error.message;
  }
}
byId('network-filter').onsubmit=event=>{
  event.preventDefault();
  networkFilter=new FormData(event.currentTarget).get('device').trim();
  networkView();
};
function updateStatus(id,error){
  const status=byId(id+'-status');
  status.hidden=!error;
  if(error){
    const timestamp=byId(id).dataset.updated;
    status.textContent=timestamp?'Data terakhir '+timestamp+' · '+error:'Data belum tersedia · '+error;
  }
}
async function refresh(){
  if(['riwayat','ringkasan','analitik'].includes(active))historyView().catch(e=>{byId('history-status').textContent='Data terakhir · '+e.message;});
  if(['ringkasan','sistem'].includes(active))systemView().catch(e=>{
    byId('storage').textContent='Status penyimpanan belum tersedia';
    updateStatus('health',e.message);
  });
  if(active==='gateway')refreshGateways().catch(e=>{gatewayMessage.textContent=e.message;});
  if(active==='jaringan')networkView();
  if(active==='pengaturan')settingsView().catch(e=>updateStatus('settings',e.message));
  if(active==='aplikasi')loadCatalog('application');
  if(active==='perangkat')loadCatalog('binding');
  if(active==='sensor')loadSensor();
}
initApplications();
navigate(false);
setInterval(()=>{if(active==='ringkasan'){snapshotId=null;refresh();}else if(['sistem','gateway','jaringan','pengaturan','aplikasi','perangkat','sensor'].includes(active))refresh();},4000);
