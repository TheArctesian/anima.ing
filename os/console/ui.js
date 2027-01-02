
(()=>{
const root=document.getElementById('anima-console'),main=root.querySelector('main'),nav=root.querySelector('nav'),overlay=root.querySelector('.overlay');
const names=['Overview','Workloads','Activity','Network','Storage','Folders','Backups','Settings'];
// The first and fifth pages keep the names that saved links and the session use.
const labels={Overview:'Home',Storage:'Drives'},labelOf=name=>labels[name]??name;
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

const {action,html,icon,notice,row,utility}=AnimaParts;
const button=(label,name,tone)=>action({label,action:name,tone});
root.querySelector('.identity').innerHTML='<span>Local session · admin</span>'+utility('Lock screen (Ctrl+Alt+L) — this computer keeps running','lock','locked');
root.querySelector('footer').innerHTML='<span id="node-label">Anima OS</span><div class="actions">'+utility('Terminal','terminal','terminal',true)+utility('Turn screen off','screen-off','screen',true)+utility('Restart','restart','renew',true)+utility('Shut down','shutdown','power',true)+'</div>';

nav.innerHTML='<small>This computer</small>'+names.map(n=>`<button data-page="${n}" aria-label="${labelOf(n)}" title="${labelOf(n)}">${icon(n)}<span>${labelOf(n)}</span></button>`).join('');
let state=null,available=[],signedIn=false,email='',locked=true,pending=0,bridge=null,poll=null,selected=null,scanState='not-scanned',scanVersion=0,networkScans=0,refreshFailed=false;
const dialog=AnimaDialog.create({root,icon,animate,reduced,role,canDismiss:()=>!locked&&!pending});
const {close,modal}=dialog;
const waiting=new Map();
// The local session publishes the kind of each operation in its unlock reply (OS3-R18).
let operationKinds={};
let lockEpoch=0,screenOffPending=false;
const unlocked=()=>!locked,supports=op=>Object.hasOwn(operationKinds,op);
const enrollment=AnimaEnrollment.create({modal,busy,refresh}),machineCheck=AnimaMachineCheck.create({call});
const display=AnimaDisplaySettings.create({call,draw,active:()=>!locked&&page==='Display'});
const maintenance=AnimaMaintenance.create({call,dialog,unlocked,changed:()=>{if(!locked)void refreshPage(page);}});
const {remoteConnectionText,showConnectionStatus}=AnimaRemoteAccess.connectionIndicator(root);
const checkRemoteAccess=AnimaRemoteAccess.checks({root,call,dialog,connectionText:remoteConnectionText});
const workloadDialogs=AnimaWorkloads.dialogs({call,dialog,active:()=>!locked&&['Workloads','Activity'].includes(page),open:(id,name,user)=>bridge.applicationTerminal(id,name,user)});
const workAdmission=AnimaWorkAdmission.create(call,()=>drawHome());
const size=value=>value<1024**4?(value/1024**3).toFixed(1)+' GiB':(value/1024**4).toFixed(1)+' TiB';
const storage=AnimaStorage.create({call,supports,redraw:()=>{if(!locked&&['Overview','Storage'].includes(page))draw();},size,dialog,unlocked,shows:()=>page==='Storage'});
const backups=AnimaBackups.create({call,supports,dialog,unlocked,size,changed:()=>{if(!locked&&page==='Backups')draw();}});
const folders=AnimaFolders.create({call,supports,dialog,unlocked,onPage:()=>page==='Folders',size,
 space:()=>state?.storage?size(state.storage.available??state.storage.total-state.storage.used)+' free':'',changed:()=>{if(!locked&&page==='Folders')draw();}});
const drawHome=()=>{if(!locked&&page==='Overview')draw();};
const home=AnimaHome.create({call,supports,changed:drawHome});
const updates=AnimaUpdates.create({call,redraw:draw,size,dialog,
 view:()=>({panel:main.querySelector('.page-content #operation-status'),onUpdates:page==='Updates'})});
const wifiReady=()=>AnimaNetwork.ready(state);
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
 const security=AnimaNetwork.security(selected),name=selected.ssid||'Hidden network';
 if(security==='Enterprise network'){modal('Enterprise Wi-Fi',html`<p>${name}</p><p>This network requires advanced configuration. Open Settings → Diagnostics & recovery for recovery options.</p>`,button('Close','close'));return;}
 const field=security==='Open network'?html`<p>This is an open network. No password is required.</p>`:html`<label>Network password<input name="password" type="password" autocomplete="off" autocapitalize="off" spellcheck="false"></label><label class="reveal-password"><input type="checkbox" data-reveal-password> Show password</label>`;
 modal('Connect to Wi-Fi',html`<p class="wifi-dialog-name">${name}</p><form id="wifi-form">${field}${action({label:'Connect',tone:'primary',glyph:'checkmark',submit:true})}</form>`,button('Cancel','close'));
}
function draw(){
 if(locked)return;
 root.querySelector('#node-label').textContent=state?.hostname?state.hostname+' · Anima OS':'Anima OS';
 nav.querySelectorAll('button').forEach(b=>b.setAttribute('aria-current',b.dataset.page===(settingsPages.includes(page)?'Settings':page)?'page':'false'));
 const screens={
 Overview:()=>home.render({state,connection:AnimaConnection.panel({state,signedIn,email}),drives:storage.summary(state),driveCheck:storage.driveCheck(),driveNeed:storage.driveNeed(),driveWarning:storage.driveWarning(),admission:workAdmission.overview(),accepted:workAdmission.accepted(),updateReady:updates.ready,stale:refreshFailed}),
 Workloads:()=>AnimaWorkloads.render(),
 Activity:()=>AnimaActivity.render(),
 Network:()=>AnimaNetwork.screen({state,available,scanState}),
 Storage:()=>storage.render(state),
 Backups:backups.render,
 Folders:folders.render,
 Display:()=>display.render(motionChoice),
 Updates:updates.render,
 Settings:AnimaSettings.preferences,
 Recovery:()=>AnimaSettings.recovery(machineCheck.render())};
 pages.show(page==='Folders'?folders.place():page,html`<section id="operation-status" class="operation-status" role="status" hidden></section>${refreshFailed?notice({tone:'warning',title:'The last refresh failed. Shown readings may be out of date.',live:true}):''}${screens[page]()}`);
 AnimaTelemetry.render(motion);updates.renderProgress();
}
function call(op,args={}){
 if(!bridge)return Promise.reject(Error('The local service is starting.'));
 const id=op==='unlock'?'unlock':crypto.randomUUID();
 if(waiting.has(id))return Promise.reject(Error('Wait for the current request.'));
 const quiet=operationKinds[op]==='background';if(!quiet)pending++;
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
 for(const part of [workAdmission,storage,backups,folders,home,machineCheck])part.clear();
 AnimaActivity.clear();
 display.clear();
 pages.clear();
 locked=true;signedIn=false;email='';state=null;available=[];selected=null;
 scanState='not-scanned';scanVersion++;enrollment.clear();updates.clear();refreshFailed=false;
 root.querySelector('#node-label').textContent='Anima OS';
 clearInterval(poll);poll=null;
 modal('Local session locked',html`<p class="lock-summary">${AnimaLockWelcome.summary()}</p>${AnimaLockWelcome.remoteLine(remoteConnectionText())}<p class="lock-description">Unlock to manage this computer. Turning off the display leaves applications and remote access running.</p><form id="unlock-form" novalidate><label>Owner password<input type="password" name="password" autocomplete="current-password" aria-describedby="unlock-feedback"></label><p class="message" id="unlock-feedback" role="alert"></p>${action({label:'Unlock',tone:'primary',glyph:'password',submit:true})}</form>`,button('Turn screen off','screen-off'),heroMotion);
}
const networkSignature=value=>JSON.stringify([value?.radio,value?.supplicant,(value?.devices||[]).filter(d=>d.type==='wifi').map(d=>d.device).sort()]);
const attentionPage=()=>page==='Overview'||page==='Activity';
AnimaActivity.connect(call,()=>{
 drawHome();
 if(!locked&&page==='Activity')AnimaActivity.updateAttention(main);
});
AnimaWorkloads.connect(call,()=>{if(!locked&&page==='Workloads')draw();});
const refreshAttention=AnimaActivity.refreshAttention;
async function refresh(redraw=true){
 if(!locked&&attentionPage())void refreshAttention();
 if(!locked&&page==='Overview'){void workAdmission.refresh();void home.refresh();void storage.readDrives();}
 try{
  const next=await call('status');if(locked)return;
  if(networkSignature(state)!==networkSignature(next)){scanVersion++;scanState='not-scanned';available=[];}
  state=next;AnimaLockWelcome.remember(next);refreshFailed=false;
 }catch(error){refreshFailed=true;throw error;}
 finally{if(redraw&&!locked){draw();if(page==='Network'&&scanState==='not-scanned')void scanNetworks();}}
}
async function go(n,focus='h1'){
 if(!names.includes(n)&&!settingsPages.includes(n))return;page=n;folders.leave();close(true);main.scrollTop=0;draw();
 if(n==='Overview')void refreshAttention();
 if(n==='Updates')await updates.refresh();
 if(n==='Network'){await refresh(false);if(!locked&&page===n){draw();if(scanState==='not-scanned')void scanNetworks();}}
 await refreshPage(n);
 if(!locked&&page===n)main.querySelector(focus)?.focus({preventScroll:true});
}
async function refreshPage(n){
 if(n==='Overview')await Promise.all([workAdmission.refresh(),home.refresh(),storage.readDrives()]);
 if(n==='Workloads')await AnimaWorkloads.refresh();
 if(n==='Activity')await refreshActivity();
 if(n==='Display')await display.refresh();
 if(n==='Storage')await storage.refresh();
 if(n==='Backups')await backups.refresh({visit:true});
 if(n==='Folders')await folders.refresh({visit:true});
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
  modal('Continue in your browser','<p>Sign in here, or choose Use my phone instead in the secure sign-in window to use your phone or another computer. Anima will return here automatically.</p>',button('Cancel sign-in','cancel-sign-in'));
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
 ['job-show',()=>AnimaJobs.show(main)],
 ['storage-refresh',()=>page==='Storage'&&storage.refresh()],
 ['home-refresh',async()=>{await Promise.all([home.settled(),storage.settled()]);if(!locked&&page==='Overview')await Promise.all([refresh().catch(()=>{}),storage.readDrives()]);}],
 ['workloads-refresh',b=>page==='Workloads'&&b.getAttribute('aria-disabled')!=='true'&&refreshPage('Workloads')],
]);
const clicks=new Map([
 ['migration-accounts',legacyAccounts],['migration-inventory',legacyInventory],['activity-refresh',refreshActivity],
 ['close',()=>close()],['remote-disconnect-confirm',confirmDisconnect],['remote-disconnect',disconnect],
 ['remote-access-status',()=>checkRemoteAccess()],['remote-access-retry-defaults',()=>checkRemoteAccess({retryDefaults:true})],
 ['remote-access-select',selectAccess],['remote-access-apply',applyAccess],
 ['settings-back',()=>go('Settings',`[data-page="${page}"]`)],
 ['connection-details',()=>checkRemoteAccess({monitoring:AnimaConnection.monitoring(state?.daemon)})],
 ['scan',scanNetworks],['radio-on',enableRadio],
 ['update-check',()=>updates.check(()=>busy('update-check',{},'Checking for updates'))],
 ['update-download',()=>updates.download()],['update-window-open',()=>updates.scheduleDialog()],
 ['update-window-cancel',()=>updates.cancelDialog()],['update-window-cancel-confirm',()=>updates.cancelWindow()],
 ['selfhost',()=>enrollment.show(false)],['selfhost-direct',()=>enrollment.show(true)],
 ['switch-account',switchAccount],['sign-in',signIn],['cancel-sign-in',cancelSignIn],['add-computer',addComputer],
 ['diagnostics',diagnose],['machine-check',machineCheck.refresh],
 ['keep-rotation',async()=>{await call('keep-rotation');if(!locked){close();await display.refresh();}}],
 ['revert',async()=>{await call('revert');if(!locked){close();await display.refresh();}}],
]);
root.addEventListener('click',async e=>{
 const b=e.target.closest('button');if(!b||b.closest('[inert]'))return;
 const name=b.dataset.action;
 if(alwaysAvailable.has(name)){alwaysAvailable.get(name)();return;}
 if(locked)return;
 if(whileBusy.has(name)){await whileBusy.get(name)(b);return;}
 if(pending&&!updates.working()&&!b.dataset.page&&!folders.moves(name))return;
 try{
  const delegated=maintenance.handle(name,b.dataset)||workloadDialogs(name,b.dataset)||storage.handle(name,b.dataset)||backups.handle(name,b.dataset)||folders.handle(name,b.dataset);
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
   input.value='';feedback.textContent=password?'':'Enter the owner password.';if(!password){input.focus();return;}
   try{operationKinds=(await call('unlock',{password}))?.operations??{};}catch(error){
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
  const step=storage.submit(form)||backups.submit(form)||folders.submit(form);if(step){await step;return;}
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
 if(!locked&&page==='Folders')folders.change(e.target);
 if(e.target.dataset.workloadFilter&&!locked&&page==='Workloads'&&AnimaWorkloads.selectFilter(e.target.dataset.workloadFilter,e.target.value))draw();
 if(e.target.matches('#display-form [name=output]'))display.select(e.target.value);
 if(e.target.id==='motion-choice'){motionChoice=e.target.value;localStorage.setItem('motion',motionChoice);syncMotion();}
});
root.addEventListener('toggle',e=>{if(e.target.tagName==='DETAILS'&&e.target.open)for(const child of e.target.children)if(child.tagName!=='SUMMARY')animate(child,[{opacity:0},{opacity:1}]);},true);
lock();
new QWebChannel(qt.webChannelTransport,channel=>{
 bridge=channel.objects.console;
 bridge.telemetryChanged.connect(text=>{const sample=JSON.parse(text);AnimaTelemetry.update(sample,motion);showConnectionStatus(sample?.remoteConnections);});
 bridge.hardwareChanged.connect(text=>{AnimaHardware.update(JSON.parse(text));drawHome();});bridge.telemetry();bridge.hostname(AnimaLockWelcome.nameComputer);
 bridge.answer.connect(text=>{const answer=JSON.parse(text),task=waiting.get(answer.id);if(!task)return;waiting.delete(answer.id);if(!task.quiet)pending=Math.max(0,pending-1);answer.ok?task.resolve(answer.value):task.reject(Object.assign(Error(answer.error),{code:answer.code}));});
 bridge.locked.connect(()=>{
  const heroMotion=!screenOffPending;screenOffPending=false;lockEpoch++;
  for(const task of waiting.values())task.reject(Error('The local session is locked.'));
  waiting.clear();pending=0;if(!locked)lock(heroMotion);
 });
 setInterval(()=>{
  if(locked||(pending&&pending!==networkScans)||!overlay.hidden)return;
  if(page==='Updates')void updates.refresh();
  void backups.tick(page==='Backups');void folders.tick(page==='Folders');
  refresh(['Overview','Network','Storage'].includes(page)).catch(()=>{if(!locked)root.querySelector('#node-label').textContent='Status unavailable · retrying';});
 },10000);
});

})();
