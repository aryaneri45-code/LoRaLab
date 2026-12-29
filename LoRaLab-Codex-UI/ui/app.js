'use strict';
const byId = id => document.getElementById(id);
const number = value => value == null ? '—' : value.toLocaleString('id-ID',{maximumFractionDigits:2});
const localTime = value => new Date(value).toLocaleString('id-ID');
async function fetchJson(url) {
  const res = await fetch(url);
  if (!res.ok) throw Error((await res.json()).message || 'Permintaan gagal');
  return res.json();
}
let active, pageNumber=1, snapshotId=null, applied=new URLSearchParams(), revision=0;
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
  for(const p of series){
    if(p[key]==null){prev=null;continue;}
    const x=6+308*p.bucket/Math.max(last,1),y=hi===lo?50:90-80*(p[key]-lo)/(hi-lo);
    if(prev && prev.bucket===p.bucket-1){
      const line=make('line');for(const [k,v] of Object.entries({x1:prev.x,y1:prev.y,x2:x,y2:y,stroke:'currentColor','stroke-width':2}))line.setAttribute(k,v);svg.append(line);
    }
    const point=make('circle');point.setAttribute('cx',x);point.setAttribute('cy',y);point.setAttribute('r',3);point.setAttribute('fill','currentColor');
    const title=make('title');title.textContent=localTime(start+p.bucket*span)+' · '+number(p[key])+' '+unit;point.append(title);svg.append(point);
    prev={bucket:p.bucket,x,y};
  }
  summary.textContent=number(lo)+' sampai '+number(hi)+' '+unit+' · N = '+count+' · '+localTime(start)+' – '+localTime(start+last*span);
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
    for(const v of [r.id,localTime(r.received_at_ms),r.gateway_name??r.eui,r.source,number(r.freq_hz==null?null:r.freq_hz/1e6),r.datr,number(r.rssi_dbm),number(r.snr_db),r.crc,r.size_bytes])tr.insertCell().textContent=v??'—';
    frag.append(tr);
  }
  byId('history-rows').replaceChildren(frag);drawAnalytics(a);
  byId('page').textContent=page.total?'Halaman '+page.page+' dari '+Math.ceil(page.total/page.limit):'Tidak ada penerimaan';
  byId('prev').disabled=page.page<=1;byId('next').disabled=page.page*page.limit>=page.total;
  byId('history-status').textContent='Snapshot '+page.snapshot_id+' · '+number(page.total)+' penerimaan sesuai filter';
  byId('csv').href='/api/v1/receptions.csv?'+q;byId('csv').hidden=false;
}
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
async function systemView(){
  const s=await fetchJson('/api/v1/system');
  byId('storage').textContent=number(s.saved)+' tersimpan · '+number(s.pending)+' dalam antrean · '+number(s.lost)+' penerimaan hilang · '+number(s.lost_contacts)+' kontak gagal disimpan';
  details('health',[['Uptime (detik)',number(s.uptime_s)],['CPU proses (% satu inti)',number(s.cpu_percent)],['Interval CPU (detik)',number(s.cpu_percent==null?null:s.cpu_interval_s)],['RAM RSS (MiB)',number(s.rss_mib)],['Database + WAL (byte)',number(s.db_bytes)],['ACK dikirim',number(s.ack)],['Penerimaan radio',number(s.accepted)],['Datagram ditolak',number(s.rejected)],['Entri rxpk ditolak',number(s.rxpk_rejected)],['Penerimaan gagal ditulis',number(s.failed)],['Penerimaan terbuang saat antre',number(s.queue_dropped)],['Keterangan metrik',s.metric_note]]);
  byId('health').dataset.updated=localTime(Date.now());
  updateStatus('health');
}
async function settingsView(){
  const s=await fetchJson('/api/v1/settings');
  details('settings',[['HTTP',s.http],['UDP',s.udp],['Database',s.database],['Berkas konfigurasi',s.config_file],['Ambang offline (detik)',number(s.offline_seconds)],['Kapasitas antrean datagram',number(s.queue_capacity)]]);
  byId('settings').dataset.updated=localTime(Date.now());
  updateStatus('settings');
}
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
  if(active==='pengaturan')settingsView().catch(e=>updateStatus('settings',e.message));
}
navigate(false);
setInterval(()=>{if(active==='ringkasan'){snapshotId=null;refresh();}else if(['sistem','gateway','pengaturan'].includes(active))refresh();},4000);
