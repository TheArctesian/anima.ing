/* The Network page: pure markup from the observed state, no requests. */
window.AnimaNetwork=(()=>{
const {action,html,icon,pageHeader}=AnimaParts;
const ready=state=>state?.devices?.some(d=>d.type==='wifi')&&state.radio==='enabled'&&state.supplicant!=='failed';
const security=n=>!n.security||n.security==='--'?'Open network':/802\.1X|EAP/.test(n.security)?'Enterprise network':'Secured network';
function wifiNotice({state,scanState}){
 if(!state)return ['Network information unavailable','Try opening Network again in a moment.'];
 if(!state.devices.some(d=>d.type==='wifi'))return ['No Wi-Fi adapter detected','Use Ethernet, or connect a Wi-Fi adapter to join a wireless network.'];
 if(state.radio==='disabled')return ['Wi-Fi is off','Turn on Wi-Fi to see available networks.'];
 if(state.supplicant==='failed')return ['Wi-Fi needs attention','Open Settings → Diagnostics & recovery to check the Wi-Fi service.'];
 if(state.radio!=='enabled')return ['Wi-Fi status unavailable','Try opening Network again in a moment.'];
 if(scanState==='scanning')return ['Looking for networks…','Available networks will appear here.'];
 if(scanState==='failed')return ['Couldn’t refresh networks','Try again, or check Diagnostics & recovery in Settings.'];
 if(scanState==='empty')return ['No networks found','Move closer to your router, then refresh.'];
 return ['Looking for networks…','Available networks will appear here.'];
}
function wifiRow(n,i){
 const kind=security(n);
 const signal=Math.max(0,Math.min(100,Number(n.signal)||0)),level=Math.max(1,Math.ceil(signal/25));
 return html`<button class="wifi-network" data-action="wifi-${i}"><span class="wifi-signal" aria-hidden="true">${[1,2,3,4].map(bar=>html`<i class="${bar<=level?'lit':''}"></i>`)}</span><span class="network-name"><strong>${n.ssid||'Hidden network'}</strong><small>${kind} · ${signal}% signal</small></span><span class="network-connect">${kind==='Enterprise network'?'Details':'Connect'}${icon('arrow-right')}</span></button>`;
}
function screen({state,available,scanState}){
 const ethernet=(state?.devices||[]).filter(d=>d.type==='ethernet'),wifi=(state?.devices||[]).filter(d=>d.type==='wifi');
 const connected=wifi.some(d=>d.state==='connected'),scanning=scanState==='scanning',[heading,line]=wifiNotice({state,scanState});
 const wired=ethernet.map(d=>html`<section class="network-card wired"><div class="network-heading">${icon('network-3')}<div><h2>Ethernet</h2><small>${d.connection&&d.connection!=='--'?d.connection:d.device}</small></div><span class="connection-state ${d.state==='connected'?'connected':''}">${d.state==='connected'?'Connected':d.state.startsWith('connecting')?'Connecting…':'Not connected'}</span></div></section>`);
 const control=ready(state)?html`<button class="quiet" data-action="scan"${scanning?' disabled':''}>${icon('renew')}${scanning?'Refreshing…':'Refresh'}</button>`:wifi.length&&state?.radio==='disabled'?action({label:'Turn on',action:'radio-on'}):'';
 const list=ready(state)&&available.length&&!scanning?html`<div class="wifi-list" aria-label="Available Wi-Fi networks">${available.map(wifiRow)}</div>`:html`<div class="network-empty" role="status"><strong>${heading}</strong><p>${line}</p></div>`;
 return html`${pageHeader({title:'Network',detail:'Manage your Ethernet and Wi-Fi connections.'})}<div class="network-settings">${wired}<section class="network-card"><div class="network-heading">${icon('connection-signal')}<div><h2>Wi-Fi</h2><small>${connected?'Connected':wifi.length?state?.radio==='disabled'?'Off':'Wireless networks':'Not available'}</small></div>${control}</div>${list}</section></div>`;
}
return {ready,security,screen};
})();
