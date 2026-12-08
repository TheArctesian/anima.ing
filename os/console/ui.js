
(()=>{
const root=document.getElementById('anima-console'),main=root.querySelector('main'),nav=root.querySelector('nav'),overlay=root.querySelector('.overlay');
const names=['Overview','Workloads','Activity','Network','Storage','Settings'];
const settingsPages=['Display','Updates','Recovery'];
const preference=matchMedia('(prefers-reduced-motion: reduce)');
const savedMotion=localStorage.getItem('motion');
let motionChoice=['system','reduced'].includes(savedMotion)?savedMotion:(window.animaInstallerReducedMotion?'reduced':'system');
const activeMotion=new Set();
const reduced=()=>motionChoice==='reduced'||(motionChoice==='system'&&preference.matches);
const tokens=getComputedStyle(root),duration=name=>parseFloat(tokens.getPropertyValue('--duration-'+name));
const role={press:duration('press'),fast:duration('fast'),base:duration('base')},easing=tokens.getPropertyValue('--ease-enter').trim();
function animate(element,frames,duration=role.base){
 if(reduced())return Promise.resolve();
 const animation=element.animate(frames,{duration,easing});
 activeMotion.add(animation);
 return animation.finished.catch(()=>{}).finally(()=>activeMotion.delete(animation));
}
function syncMotion(){
 root.dataset.reduced=String(reduced());
 if(reduced()){AnimaHero.stop();for(const animation of activeMotion)animation.finish();}
}
preference.addEventListener('change',syncMotion);
syncMotion();
const motion={animate,reduced,role};
const pages=AnimaPages.create({main,...motion});

let page='Overview';

const {action,html,icon,notice,pageHeader,pageLink,row,section,trusted,utility}=AnimaParts;
const button=(label,name,tone)=>action({label,action:name,tone});
root.querySelector('.identity').innerHTML='<span>Local session · admin</span>'+utility('Lock screen (Ctrl+Alt+L) — node keeps running','lock','locked');
root.querySelector('footer').innerHTML='<span id="node-label">Anima OS</span><div class="actions">'+utility('Administration terminal','terminal','terminal')+utility('Turn screen off','screen-off','screen',true)+utility('Restart computer','restart','renew')+utility('Shut down computer','shutdown','power')+'</div>';

nav.innerHTML='<small>This computer</small>'+names.map(n=>`<button data-page="${n}" aria-label="${n}" title="${n}">${icon(n)}<span>${n}</span></button>`).join('');
let state=null,available=[],signedIn=false,email='',locked=true,pending=0,bridge=null,poll=null,selected=null,scanState='not-scanned',scanVersion=0,networkScans=0,refreshFailed=false;
const dialog=AnimaDialog.create({root,icon,animate,reduced,role,canDismiss:()=>!locked&&!pending});
const {close,modal}=dialog;
const waiting=new Map();
let lockEpoch=0,screenOffPending=false;
const unlocked=()=>!locked;
const enrollment=AnimaEnrollment.create({modal,busy,refresh});
const display=AnimaDisplaySettings.create({call,draw,active:()=>!locked&&page==='Display'});
const maintenance=AnimaMaintenance.create({call,dialog,unlocked,changed:()=>{if(!locked)void refreshPage(page);}});
const {remoteConnectionText,showConnectionStatus}=AnimaRemoteAccess.connectionIndicator(root);
const checkRemoteAccess=AnimaRemoteAccess.checks({root,call,dialog,connectionText:remoteConnectionText});
const workloadDialogs=AnimaWorkloads.dialogs({call,dialog,active:()=>!locked&&['Workloads','Activity'].includes(page),open:(id,name,user)=>bridge.applicationTerminal(id,name,user)});
const workAdmission=AnimaWorkAdmission.create(call,()=>{
 const panel=main.querySelector('.page-content [data-overview-admission]');
 if(!locked&&page==='Overview'&&panel)panel.innerHTML=workAdmission.render();
});
const size=value=>(value/1024**3).toFixed(1)+' GiB';
const storage=AnimaStorage.create({call,redraw:()=>{if(!locked&&page==='Storage')draw();},size});
const updates=AnimaUpdates.create({call,redraw:draw,size,dialog,
 view:()=>({panel:main.querySelector('.page-content #operation-status'),onUpdates:page==='Updates'})});
const unitLabel=value=>({active:'Running',inactive:'Stopped',failed:'Needs attention',activating:'Starting',deactivating:'Stopping',unknown:'Unavailable'}[value]||'Not yet checked');
const networkLabel=()=>state?.devices?.find(d=>d.state==='connected')?.connection||'No active connection';
function connectionPanel(){
 if(state?.enrolled)return html`<section class="connection"><div><h2>Enrollment saved</h2><p>Monitoring is ${unitLabel(state.daemon).toLowerCase()}. Hub reachability has not been verified.</p></div>${button('Connection details','connection-details')}</section>`;
 if(signedIn)return html`<section class="connection"><div><h2>Add this computer</h2><p>Signed in as ${email}. Add ${state?.hostname||'this computer'} to your account’s hub.</p></div><div class="actions">${button('Add this computer','add-computer','primary')}${button('Use another account','switch-account')}</div></section><p class="hint">This connects monitoring, SSH and remote desktop through your private hub. Remote sessions require your admin credentials and the hub’s access permissions.</p>`;
 return html`<section class="connection"><div><h2>Connect to Anima</h2><p>Sign in, then confirm that you want to add this computer.</p></div><div class="actions">${button('Sign in to Anima','sign-in','primary')}${button('Connect to your hub','selfhost')}</div></section>`;
}
const wifiReady=()=>state?.devices?.some(d=>d.type==='wifi')&&state.radio==='enabled'&&state.supplicant!=='failed';
const networkSecurity=n=>!n.security||n.security==='--'?'Open network':/802\.1X|EAP/.test(n.security)?'Enterprise network':'Secured network';
function wifiNotice(){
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
 const signal=Math.max(0,Math.min(100,Number(n.signal)||0)),level=Math.max(1,Math.ceil(signal/25)),security=networkSecurity(n);
 return html`<button class="wifi-network" data-action="wifi-${i}"><span class="wifi-signal" aria-hidden="true">${[1,2,3,4].map(bar=>html`<i class="${bar<=level?'lit':''}"></i>`)}</span><span class="network-name"><strong>${n.ssid||'Hidden network'}</strong><small>${security} · ${signal}% signal</small></span><span class="network-connect">${security==='Enterprise network'?'Details':'Connect'}${icon('arrow-right')}</span></button>`;
}
function networkScreen(){
 const ethernet=(state?.devices||[]).filter(d=>d.type==='ethernet'),wifi=(state?.devices||[]).filter(d=>d.type==='wifi');
 const connected=wifi.some(d=>d.state==='connected'),scanning=scanState==='scanning',[heading,line]=wifiNotice();
 const wired=ethernet.map(d=>html`<section class="network-card wired"><div class="network-heading">${icon('network-3')}<div><h2>Ethernet</h2><small>${d.connection&&d.connection!=='--'?d.connection:d.device}</small></div><span class="connection-state ${d.state==='connected'?'connected':''}">${d.state==='connected'?'Connected':d.state.startsWith('connecting')?'Connecting…':'Not connected'}</span></div></section>`);
 const control=wifiReady()?html`<button class="quiet" data-action="scan"${scanning?' disabled':''}>${icon('renew')}${scanning?'Refreshing…':'Refresh'}</button>`:wifi.length&&state?.radio==='disabled'?button('Turn on','radio-on'):'';
 const list=wifiReady()&&available.length&&!scanning?html`<div class="wifi-list" aria-label="Available Wi-Fi networks">${available.map(wifiRow)}</div>`:html`<div class="network-empty" role="status"><strong>${heading}</strong><p>${line}</p></div>`;
 return html`${pageHeader({title:'Network',detail:'Manage your Ethernet and Wi-Fi connections.'})}<div class="network-settings">${wired}<section class="network-card"><div class="network-heading">${icon('connection-signal')}<div><h2>Wi-Fi</h2><small>${connected?'Connected':wifi.length?state?.radio==='disabled'?'Off':'Wireless networks':'Not available'}</small></div>${control}</div>${list}</section></div>`;
}
async function scanNetworks(){
 if(!wifiReady()||scanState==='scanning'||locked)return;
 const version=++scanVersion;networkScans++;scanState='scanning';available=[];if(page==='Network')draw();
 try{
  const networks=await call('scan');if(locked||version!==scanVersion||!wifiReady())return;
  const strongest=new Map();
  for(const n of networks.sort((a,b)=>Number(b.signal)-Number(a.signal))){const key=JSON.stringify([n.device,n.ssid||n.bssid,n.security]);if(!strongest.has(key))strongest.set(key,n);}
  available=[...strongest.values()];scanState=available.length?'found':'empty';
 }catch(error){if(locked||version!==scanVersion)return;scanState='failed';available=[];}
 finally{networkScans--;if(!locked&&version===scanVersion&&page==='Network')draw();}
}
function wifiDialog(network){
 selected=network;if(!selected)return;
 const security=networkSecurity(selected),name=selected.ssid||'Hidden network';
 if(security==='Enterprise network'){modal('Enterprise Wi-Fi',html`<p>${name}</p><p>This network requires advanced configuration. Open Settings → Diagnostics & recovery for recovery options.</p>`,button('Close','close'));return;}
 const field=security==='Open network'?html`<p>This is an open network. No password is required.</p>`:html`<label>Network password<input name="password" type="password" autocomplete="off"></label>`;
 modal('Connect to Wi-Fi',html`<p class="wifi-dialog-name">${name}</p><form id="wifi-form">${field}${action({label:'Connect',tone:'primary',glyph:'checkmark',submit:true})}</form>`,button('Cancel','close'));
}
function draw(){
 if(locked)return;
 root.querySelector('#node-label').textContent=state?.hostname?state.hostname+' · Anima OS':'Anima OS';
 nav.querySelectorAll('button').forEach(b=>b.setAttribute('aria-current',b.dataset.page===(settingsPages.includes(page)?'Settings':page)?'page':'false'));
 const screens={
 Overview:overviewScreen,
 Workloads:()=>AnimaWorkloads.render(),
 Activity:()=>AnimaActivity.render(),
 Network:networkScreen,
 Storage:()=>storage.render(state),
 Settings:()=>html`${pageHeader({title:'Settings',detail:'Display preferences, system updates and local recovery.'})}${row({title:'Private remote access',details:'SSH, RDP and VNC through your enrolled device',value:button('Manage','remote-access-status'),glyph:'activity'})}<div class="settings-list">${pageLink('Display','Display & accessibility','Orientation and reduced motion')}${pageLink('Updates','OS updates','Check, stage or roll back a verified update')}${pageLink('Recovery','Diagnostics & recovery','Check services and find recovery options')}</div>`,
 Display:()=>display.render(motionChoice),
 Updates:updates.render,
 Recovery:()=>html`${pageHeader({title:'Diagnostics & recovery',detail:'Check this computer even when the hub is unavailable.',back:{label:'Settings',action:'settings-back'}})}${row({title:'System diagnostics',details:'Radio, network and monitoring checks',value:button('Run checks','diagnostics'),glyph:'activity'})}${row({title:'Maintenance',details:'Review running work and power readiness',value:button('Review','maintenance-review'),glyph:'activity'})}${pageLink('Updates','OS rollback','Review the previous system and restart deliberately')}<details><summary>Advanced recovery</summary><p>Press Ctrl+Alt+F2 and log in as admin. Return with Ctrl+Alt+F7. OS rollback is also available from the boot menu.</p><p>These options do not restore backups or erase your data.</p></details>`};
 pages.show(page,html`<section id="operation-status" class="operation-status" role="status" hidden></section>${refreshFailed?notice({tone:'warning',title:'The last refresh failed. Shown readings may be out of date.',live:true}):''}${screens[page]()}`);
 AnimaTelemetry.render(motion);updates.renderProgress();
}
function overviewScreen(){
 const storageText=state?size(state.storage.available??state.storage.total-state.storage.used)+' available of '+size(state.storage.total):'Not yet checked';
 const attention=(title,detail)=>notice({children:html`${title} ${detail}`});
 return html`${pageHeader({title:state?.hostname||'This computer',detail:'Local management · Anima OS'})}${connectionPanel()}<div data-attention-overview aria-live="polite">${AnimaActivity.overview()}</div><div data-overview-admission>${trusted(workAdmission.render())}</div>${state?.daemon==='failed'?notice({tone:'warning',children:html`Monitoring needs attention. ${pageLink('Recovery','Open diagnostics','Check the local service')}`}):''}${updates.ready?attention('An OS update is ready.',pageLink('Updates','Review update','Restart only when you are ready')):''}${section({title:'Local resources',children:html`<div id="telemetry-readings"></div>`})}<div class="summary-grid"><section><h2>Network</h2><p>${networkLabel()}</p>${pageLink('Network','Network settings','Adapters and Wi-Fi')}</section><section><h2>Persistent storage</h2><p>${storageText}</p>${pageLink('Storage','Storage details','Disks and capacity')}</section></div>`;
}
function call(op,args={}){
 if(!bridge)return Promise.reject(Error('The local service is starting.'));
 const id=op==='unlock'?'unlock':crypto.randomUUID();
 if(waiting.has(id))return Promise.reject(Error('Wait for the current request.'));
 const quiet=op==='code-attention'||op==='workloads'||op==='work-admission'||op==='data-volumes'||op==='workload-logs'||op==='workload-build-logs'||op==='remote-access-status'||op==='update-status';if(!quiet)pending++;
 return new Promise((resolve,reject)=>{waiting.set(id,{resolve,reject,quiet});bridge.request(JSON.stringify({id,op,args}));});
}
function errorMessage(error){
 let message=overlay.querySelector('.message');
 if(overlay.hidden){modal('Unable to finish','<p class="message"></p>',button('Close','close'));message=overlay.querySelector('.message');}
 if(!message){message=document.createElement('p');message.className='message';overlay.querySelector('.dialog').append(message);}
 message.textContent=error.message;
 if(!locked&&!overlay.querySelector('[data-action=close]'))overlay.querySelector('.actions').innerHTML=button('Close','close');
}
function lock(heroMotion=true){
 AnimaWorkloads.clear();
 workAdmission.clear();
 storage.clear();
 AnimaActivity.clear();
 display.clear();
 pages.clear();
 locked=true;signedIn=false;email='';state=null;available=[];selected=null;
 scanState='not-scanned';scanVersion++;enrollment.clear();updates.clear();refreshFailed=false;
 root.querySelector('#node-label').textContent='Anima OS';
 clearInterval(poll);poll=null;
 modal('Local session locked',html`<p class="lock-summary">Your node keeps working.</p><p class="remote-connections" data-remote-connections role="status">${remoteConnectionText()}</p><p class="lock-description">Unlock to manage this computer. Turning off the display leaves applications and remote access running.</p><form id="unlock-form"><label>Local admin password<input type="password" name="password" autocomplete="current-password" aria-describedby="unlock-feedback" required></label><p class="message" id="unlock-feedback" role="alert"></p>${action({label:'Unlock',tone:'primary',glyph:'password',submit:true})}</form>`,button('Turn screen off','screen-off'),heroMotion);
}
const networkSignature=value=>JSON.stringify([value?.radio,value?.supplicant,(value?.devices||[]).filter(d=>d.type==='wifi').map(d=>d.device).sort()]);
const attentionPage=()=>page==='Overview'||page==='Activity';
AnimaActivity.connect(call,()=>{
 if(!locked&&attentionPage())AnimaActivity.updateAttention(main);
});
AnimaWorkloads.connect(call,()=>{if(!locked&&page==='Workloads')draw();});
const refreshAttention=AnimaActivity.refreshAttention;
async function refresh(redraw=true){
 if(!locked&&attentionPage())void refreshAttention();
 if(!locked&&page==='Overview')void workAdmission.refresh();
 try{
  const next=await call('status');if(locked)return;
  if(networkSignature(state)!==networkSignature(next)){scanVersion++;scanState='not-scanned';available=[];}
  state=next;refreshFailed=false;
 }catch(error){refreshFailed=true;throw error;}
 finally{if(redraw&&!locked){draw();if(page==='Network'&&scanState==='not-scanned')void scanNetworks();}}
}
async function go(n,focus='h1'){
 if(!names.includes(n)&&!settingsPages.includes(n))return;page=n;close(true);main.scrollTop=0;draw();
 if(n==='Overview')void refreshAttention();
 if(n==='Updates')await updates.refresh();
 if(n==='Network'){await refresh(false);if(!locked&&page===n){draw();if(scanState==='not-scanned')void scanNetworks();}}
 await refreshPage(n);
 if(!locked&&page===n)main.querySelector(focus)?.focus({preventScroll:true});
}
async function refreshPage(n){
 if(n==='Overview')await workAdmission.refresh();
 if(n==='Workloads')await AnimaWorkloads.refresh();
 if(n==='Activity')await refreshActivity();
 if(n==='Display')await display.refresh();
 if(n==='Storage')await storage.refresh();
}
async function refreshActivity(){
 void refreshAttention();await AnimaActivity.refresh();if(!locked&&page==='Activity')draw();
}
async function busy(op,args,label){
 modal(label,'<p>Please wait. This is a real operation on this computer.</p>','');
 try{const result=await call(op,args);close(true);return result;}catch(error){errorMessage(error);throw error;}
}
function signIn(){
 return busy('sign-in',{},'Opening secure sign-in').then(()=>{
  modal('Continue in your browser','<p>Sign in here, or choose QR / code in the secure sign-in window to use your phone or another computer. Anima will return here automatically.</p>',button('Cancel sign-in','cancel-sign-in'));
  poll=setInterval(async()=>{if(pending||locked)return;try{const result=await call('sign-in-poll');if(result.signedIn){clearInterval(poll);poll=null;signedIn=true;email=result.email;close(true);draw();}}catch(error){clearInterval(poll);poll=null;errorMessage(error);}},1000);
 });
}
async function legacyAccounts(){
 const result=await dialog.guard(call('migration-accounts'),{active:unlocked});
 if(result===dialog.superseded)return;
 const inspect=account=>action({label:'Inspect',action:'migration-inventory',glyph:null,disabled:!account.defaultStorageDetected,data:{uid:account.uid}});
 modal('Legacy Podman inventory',html`<p>${result.note}</p>${result.accounts.map(account=>row({title:account.user,
  details:`UID ${account.uid} · ${account.defaultStorageDetected?'Storage detected':'No standard storage'}`,actions:[inspect(account)]}))}`,button('Close','close'));
}
async function legacyInventory(b){
 const result=await dialog.guard(call('migration-inventory',{uid:Number(b.dataset.uid)}),{active:unlocked});
 if(result!==dialog.superseded)modal('Migration inventory',AnimaWorkloads.legacy(result),button('Close','close'));
}
function confirmDisconnect(b){
 const protocol=b.dataset.protocol;if(!['RDP','VNC'].includes(protocol))return;
 modal('Disconnect '+protocol+' clients?','<p>This restarts only the graphical transport. You may be disconnected. The shared console and applications keep running, and its lock state stays unchanged. Allowed clients can reconnect.</p>',
  html`${button('Cancel','close')}${action({label:'Disconnect clients',action:'remote-disconnect',tone:'danger',glyph:null,data:{protocol}})}`);
}
async function disconnect(b){
 await busy('remote-disconnect',{protocol:b.dataset.protocol,confirmed:true},'Disconnecting clients');
 if(!locked)await checkRemoteAccess();
}
function selectAccess(b){
 const {protocol,port,enabled}=b.dataset;
 modal('Change private access',html`<p>${enabled==='true'?'Allow new '+protocol+' connections through your private link? Your hub permissions still apply.':'Disable '+protocol+' and disconnect its sessions through the private link?'}</p>${action({label:'Confirm',action:'remote-access-apply',glyph:null,data:{port,enabled}})}`,button('Cancel','close'));
}
async function applyAccess(b){
 const access=await dialog.guard(call('remote-access-set',{port:Number(b.dataset.port),enabled:b.dataset.enabled==='true',confirmed:true}),{active:unlocked});
 if(access!==dialog.superseded)await checkRemoteAccess({access});
}
async function switchAccount(){await call('cancel-sign-in');signedIn=false;email='';draw();await signIn();}
async function cancelSignIn(){clearInterval(poll);poll=null;await call('cancel-sign-in');close();draw();}
async function addComputer(){await busy('enroll',{},'Adding this computer');signedIn=false;await refresh();}
async function enableRadio(){await busy('radio-on',{},'Enabling Wi-Fi');state=await call('status');scanState='not-scanned';await go('Network');}
async function diagnose(){
 const result=await busy('diagnostics',{},'Checking the system');
 modal('System diagnostics',AnimaDiagnostics.rows(result),action({label:'Done',action:'close',tone:'primary',glyph:'checkmark'}));
}
const alwaysAvailable=new Map([
 ['lock',()=>bridge.lock()],
 ['screen-off',()=>{if(!bridge)return;screenOffPending=true;AnimaHero.stop();bridge.screenOff();}],
]);
const whileBusy=new Map([
 ['terminal',()=>bridge.terminal()],
 ['storage-refresh',()=>page==='Storage'&&storage.refresh()],
 ['workloads-refresh',b=>page==='Workloads'&&b.getAttribute('aria-disabled')!=='true'&&refreshPage('Workloads')],
]);
const clicks=new Map([
 ['migration-accounts',legacyAccounts],['migration-inventory',legacyInventory],['activity-refresh',refreshActivity],
 ['close',()=>close()],['remote-disconnect-confirm',confirmDisconnect],['remote-disconnect',disconnect],
 ['remote-access-status',()=>checkRemoteAccess()],['remote-access-retry-defaults',()=>checkRemoteAccess({retryDefaults:true})],
 ['remote-access-select',selectAccess],['remote-access-apply',applyAccess],
 ['settings-back',()=>go('Settings',`[data-page="${page}"]`)],
 ['connection-details',()=>checkRemoteAccess({monitoring:unitLabel(state?.daemon)})],
 ['scan',scanNetworks],['radio-on',enableRadio],
 ['update-check',()=>updates.check(()=>busy('update-check',{},'Checking for updates'))],
 ['update-download',()=>updates.download()],['update-window-open',()=>updates.scheduleDialog()],
 ['update-window-cancel',()=>updates.cancelDialog()],['update-window-cancel-confirm',()=>updates.cancelWindow()],
 ['selfhost',()=>enrollment.show(false)],['selfhost-direct',()=>enrollment.show(true)],
 ['switch-account',switchAccount],['sign-in',signIn],['cancel-sign-in',cancelSignIn],['add-computer',addComputer],
 ['diagnostics',diagnose],
 ['keep-rotation',async()=>{await call('keep-rotation');if(!locked){close();await display.refresh();}}],
 ['revert',async()=>{await call('revert');if(!locked){close();await display.refresh();}}],
]);
root.addEventListener('click',async e=>{
 const b=e.target.closest('button');if(!b||b.closest('[inert]'))return;
 const name=b.dataset.action;
 if(alwaysAvailable.has(name)){alwaysAvailable.get(name)();return;}
 if(locked)return;
 if(whileBusy.has(name)){await whileBusy.get(name)(b);return;}
 if(pending&&!updates.working()&&!b.dataset.page)return;
 try{
  const delegated=maintenance.handle(name,b.dataset)||workloadDialogs(name,b.dataset);
  if(delegated){await delegated;return;}
  if(b.dataset.page){await go(b.dataset.page);return;}
  if(name?.startsWith('wifi-')){wifiDialog(available[Number(name.slice(5))]);return;}
  await clicks.get(name)?.(b);
 }catch(error){if(name==='add-computer'){signedIn=false;email='';draw();}if(!locked)errorMessage(error);}
});
root.addEventListener('submit',async e=>{
 e.preventDefault();const form=e.target,epoch=lockEpoch;if(form.closest('[inert]')||(pending&&!updates.working()))return;
 try{
  if(form.id==='unlock-form'){
   const input=form.elements.password,feedback=form.querySelector('#unlock-feedback'),password=input.value;
   input.value='';feedback.textContent='';
   try{await call('unlock',{password});}catch(error){
    if(epoch===lockEpoch&&form.isConnected){feedback.textContent=error.message;input.focus();}
    return;
   }
   if(epoch!==lockEpoch)return;
   locked=false;draw();close();void updates.refresh();
   await refresh();
   await refreshPage(page);
   return;
  }
  if(locked)return;
  if(form.id==='activation-window-form'){await updates.saveWindow(form);return;}
  if(form.id==='install-code-form'||form.id==='selfhost-form'){await enrollment.submit(form);return;}
  if(form.id==='wifi-form'){
   const password=form.elements.password?.value||'';if(form.elements.password)form.elements.password.value='';
   await busy('connect',{device:selected.device,bssid:selected.bssid,password},'Connecting to Wi-Fi');await refresh();
  }
  if(form.id==='display-form')await display.preview(form,dialog);
 }catch(error){if(epoch===lockEpoch)errorMessage(error);}
});
document.addEventListener('keydown',e=>{if(e.ctrlKey&&e.altKey&&e.key.toLowerCase()==='l'&&bridge){e.preventDefault();bridge.lock();}});
root.addEventListener('change',e=>{
 if(e.target.dataset.workloadFilter&&!locked&&page==='Workloads'&&AnimaWorkloads.selectFilter(e.target.dataset.workloadFilter,e.target.value))draw();
 if(e.target.matches('#display-form [name=output]'))display.select(e.target.value);
 if(e.target.id==='motion-choice'){motionChoice=e.target.value;localStorage.setItem('motion',motionChoice);syncMotion();}
});
root.addEventListener('toggle',e=>{if(e.target.tagName==='DETAILS'&&e.target.open)for(const child of e.target.children)if(child.tagName!=='SUMMARY')animate(child,[{opacity:0},{opacity:1}]);},true);
lock();
new QWebChannel(qt.webChannelTransport,channel=>{
 bridge=channel.objects.console;
 bridge.telemetryChanged.connect(text=>{const sample=JSON.parse(text);AnimaTelemetry.update(sample,motion);showConnectionStatus(sample?.remoteConnections);});
 bridge.telemetry();
 bridge.answer.connect(text=>{const answer=JSON.parse(text),task=waiting.get(answer.id);if(!task)return;waiting.delete(answer.id);if(!task.quiet)pending=Math.max(0,pending-1);answer.ok?task.resolve(answer.value):task.reject(Error(answer.error));});
 bridge.locked.connect(()=>{
  const heroMotion=!screenOffPending;screenOffPending=false;lockEpoch++;
  for(const task of waiting.values())task.reject(Error('The local session is locked.'));
  waiting.clear();pending=0;if(!locked)lock(heroMotion);
 });
 setInterval(()=>{
  if(locked||(pending&&pending!==networkScans)||!overlay.hidden)return;
  if(page==='Updates')void updates.refresh();
  refresh(['Overview','Network','Storage'].includes(page)).catch(()=>{if(!locked)root.querySelector('#node-label').textContent='Status unavailable · retrying';});
 },10000);
});

})();
