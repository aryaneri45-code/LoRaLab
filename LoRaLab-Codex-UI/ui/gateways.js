const gatewayForm = document.getElementById('gateway-form');
const gatewayTable = document.getElementById('gateway-list');
const gatewayMessage = document.getElementById('gateway-message');
async function gatewayRequest(url, method, body) {
  const response = await fetch(url, {method, headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  const data = await response.json();
  if (!response.ok) throw Error(data.message);
  return data;
}
async function refreshGateways() {
  const response = await fetch('/api/v1/gateways');
  if (!response.ok) throw Error('Daftar gateway belum tersedia');
  const {items} = await response.json();
  const fragment = document.createDocumentFragment();
  for (const g of items) {
    const row = document.createElement('tr');
    const label = {registered:'Terdaftar',detected:'Terdeteksi',archived:'Diarsipkan'}[g.registration];
    const contact = {online:'Online',offline:'Offline',unseen:'Belum terlihat'}[g.status];
    for (const field of [g.eui,g.name ?? '—',label,contact,g.last_seen_at ? new Date(g.last_seen_at).toLocaleString('id-ID') : '—',g.last_radio_at ? new Date(g.last_radio_at).toLocaleString('id-ID') : '—']) row.insertCell().textContent=field;
    const edit = document.createElement('button');
    edit.className='ll-btn';edit.textContent=g.registration==='detected'?'Klaim':'Edit';
    edit.onclick=()=>{gatewayForm.elements.eui.value=g.eui;gatewayForm.elements.name.value=g.name??'';gatewayForm.elements.name.focus();};
    const archive = document.createElement('button');
    archive.className='ll-btn';archive.textContent=g.registration==='archived'?'Pulihkan':'Arsipkan';
    archive.onclick=async()=>{try{await gatewayRequest('/api/v1/gateways/'+g.eui,'PATCH',{archived:g.registration!=='archived'});await refreshGateways();}catch(e){gatewayMessage.textContent=e.message;}};
    row.insertCell().append(edit,archive);
    fragment.append(row);
  }
  gatewayTable.replaceChildren(fragment);
  gatewayTable.dataset.registered=JSON.stringify(items.filter(g=>g.registered_at!=null).map(g=>g.eui));
  document.getElementById('no-gateways').hidden=items.length>0;
}
gatewayForm.onsubmit=async e=>{
  e.preventDefault();
  const eui=gatewayForm.elements.eui.value.trim().toLowerCase(),name=gatewayForm.elements.name.value.trim();
  const edit=JSON.parse(gatewayTable.dataset.registered??'[]').includes(eui);
  try{
    await gatewayRequest('/api/v1/gateways'+(edit?'/'+eui:''),edit?'PATCH':'POST',edit?{name}:{eui,name});
    gatewayForm.reset();gatewayMessage.textContent='Gateway tersimpan';await refreshGateways();
  }catch(err){gatewayMessage.textContent=err.message;}
};
refreshGateways().catch(e=>{gatewayMessage.textContent=e.message;});
