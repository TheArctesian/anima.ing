const callbacks={};
window.fixture={calls:[],pending:0,enrolled:false,signedIn:false,scan:[],download:false,failScan:false,radio:'enabled',devices:null,scanDelay:20,connections:[],enrollments:[],screenOff:0};
// The answers have the members and the values of crates/anima-os-session (home/shape.rs, storage.rs) and
// crates/anima-os-storage (drives.rs, usage.rs).
const GB=1024**3;
const at=()=>Math.floor(Date.now()/1000);
const iso=(ago=0)=>new Date(Date.now()-ago*1000).toISOString();
const read=value=>({state:'known',at:at(),value});
const savedReading=(rest,ago=60)=>({schema:1,readAt:iso(ago),...rest,age:{state:'known',seconds:ago}});
const driveReading=(id,model,rest)=>({id,model,serial:'S'+model.length+'K2',bytes:128*GB,role:'data',bus:'sata',health:'good',reason:null,temperatureC:34,wearPercent:null,errors:{read:0,write:0,corruption:0},lastTest:null,...rest});
const driveReport=drives=>{const report=savedReading({protection:{state:'none',canLose:0},drives});for(const drive of drives)drive.healthAt??=drive.health==='unknown'?null:report.readAt;return report;};
const systemDrive=()=>driveReading('5f0c2a9be1d34786','Preview SSD',{role:'system',bus:'nvme',temperatureC:41,wearPercent:6,lastTest:{kind:'short',result:'passed',at:iso(86_400)}});
const systemDisk=()=>({name:'nvme0n1',kind:'nvme',bytes:128*GB,mounted:true,health:'good',temperature:41});
// A server where every part was read and nothing needs a person. The system counts no working agents and knows no time of an update check.
const quietServer={
 get home(){return {schema:1,sampledAt:at(),host:'anima-node-demo',health:read({level:'ok',reasons:[],notChecked:['backups']}),
  needsYou:read({items:[],more:0,complete:true}),readings:read({cpu:7,memoryPercent:18.7,memoryUsed:3*GB,memoryTotal:16*GB,uptime:3900}),
  apps:read({running:0,stopped:0,unhealthy:0,unknown:0,items:[],more:0}),drives:read({system:{used:18*GB,available:110*GB,total:128*GB},volumes:[],disks:[systemDisk()],more:0}),
  agents:read({working:0,waiting:0,complete:false}),jobs:read({active:[],attention:[],more:0,scope:'machine',complete:true}),
  updates:read({installed:'preview',staged:null,checkedAt:null,boot:'current'}),work:read({admission:'open'}),backups:{state:'unsupported'}};},
 get drives(){return driveReport([systemDrive()]);},
 usage:null,
};
// One server at work, the same machine in every read: a long job, an app and a drive that need a person, a session
// that waits, new work on hold, and what fills the system drive.
fixture.busyServer=()=>{
 const archive={bytes:4000787030016,used:1500*GB},volume='6318ea8b-0bfa-44d1-8d7a-92408bbbf178';
 const job=(id,kind,rest)=>({id:'019b6a00-0000-7000-8000-00000000000'+id,kind,subject:null,state:'running',step:null,percent:null,since:at()-600+id,...rest});
 const container=(letter,name,state,rest)=>({id:letter.repeat(64),name,state,status:state==='running'?'Up 1 hour':'Exited',image:'example/'+name,project:name,service:name,...rest});
 fixture.containers=[container('a','photos','running'),container('b','films','running'),container('c','notes','running'),container('d','recorder','exited'),
  container('e','workshop-web','running',{status:'Up 1 hour (unhealthy)',health:'unhealthy'})];
 fixture.attention={entries:[{workspace:'abc12345-0000-4000-8000-000000000001',generation:3,waitingThreads:1}],complete:true};
 fixture.workAdmission='draining';
 fixture.blockDrives=[{type:'disk',name:'nvme0n1',model:'Preview SSD',size:128*GB},{type:'disk',name:'sda',model:'Archive disk',size:archive.bytes}];
 const space={used:archive.used,available:archive.bytes-archive.used,total:archive.bytes};
 fixture.dataVolumes=[{uuid:volume,model:'Archive disk',mountpoint:'/persist/volumes/'+volume,state:'mounted',capacity:space}];
 const home=quietServer.home;
 const needs=[['app-trouble','problem','apps'],['drive-watch','warning','drives'],['job-attention','warning','jobs'],['work-held','warning','agents'],['agent-waiting','info','agents']];
 home.health=read({level:'problem',reasons:needs.filter(([,severity])=>severity!=='info').map(([id])=>id),notChecked:['backups']});
 home.needsYou=read({items:needs.map(([id,severity,page])=>({id,severity,page,count:1})),more:0,complete:true});
 home.apps=read({running:3,stopped:1,unhealthy:1,unknown:0,items:[['workshop-web','unhealthy'],['recorder','stopped'],['films','running'],['notes','running'],['photos','running']].map(([name,state])=>({id:'project:'+name,name,state})),more:0});
 home.drives.value.volumes=[{name:'Archive disk',state:'mounted',space}];
 home.drives.value.disks=[{name:'sda',kind:'hdd',bytes:archive.bytes,mounted:true,health:'watch',temperature:34},systemDisk()];
 home.agents=read({working:0,waiting:1,complete:false});
 home.work=read({admission:'held'});
 home.jobs=read({active:[job(1,'drive-check',{state:'queued',subject:'Preview SSD'}),job(2,'drive-check',{subject:'Archive disk',step:'checking',percent:62})],
  attention:[job(3,'app-update',{subject:'recorder',state:'failed',step:'download'})],more:0,scope:'machine',complete:true});
 if(fixture.backups){home.backups=fixture.homeBackups();home.health.value.notChecked=[];}
 fixture.home=home;
 fixture.drives=driveReport([systemDrive(),driveReading('a83be07c41d2596f','Archive disk',{bytes:archive.bytes,health:'watch',reason:'bad-sectors',errors:{read:2,write:0,corruption:0}})]);
 // For a check of a drive that gives no reading.
 fixture.silentDrive=driveReading('17d94ce2b06af385','USB box',{bytes:2000*GB,bus:'usb',health:'unknown',reason:'usb-adapter',healthAt:null,temperatureC:null});
 fixture.usage=savedReading({total:128*GB,free:110*GB,kinds:[['system',4*GB,false],['workspaces',3*GB,false],['apps',4*GB,true],['app-data',5*GB,true],['other',2*GB,false]]
  .map(([kind,bytes,estimated])=>({kind,bytes,estimated})),notMeasured:[]});
};
fixture.quietServer=()=>{for(const part of ['home','drives','usage','containers','attention','workAdmission','blockDrives','dataVolumes','silentDrive'])delete fixture[part];};
const machine=()=>({hostname:'anima-node-demo',enrolled:fixture.enrolled,daemon:'inactive',supplicant:'active',network:'70:full',radio:fixture.radio,devices:fixture.devices||[{device:'enp1s0',type:'ethernet',state:'connected',connection:'Wired connection'},{device:'wlan0',type:'wifi',state:'disconnected',connection:''}],storage:{used:18*1024**3,total:128*1024**3},drives:fixture.blockDrives??[{type:'disk',name:'nvme0n1',model:'Preview SSD',size:128*1024**3}]});
fixture.machineReport={schema:1,checks:[
 ['docker','Docker','problem','Docker stopped with an error, so no application or agent runs. Look at Disk here, then restart this computer.'],
 ['disk','Disk','ok','92.4 GiB of 128.0 GiB is free.'],
 ['memory','Memory','ok','12.8 GiB of 16.0 GiB memory is available.'],
 ['network','Network','ok','This computer is connected to a network.'],
 ['private-link','Private link','ok','The private link runs and your hub answers.'],
 ['updates','Updates','ok','No update has failed.'],
 ['workspace-image','Workspace image','could-not-check','The workspace image could not be read. Look at Docker first.'],
 ['agent-sign-in','Agent sign-in','could-not-check','There is no agent workspace yet, so there is no sign-in to check.'],
 ['clock','Clock','ok','The clock is set from a time server.'],
 ['watchdog','Watchdog','ok','The watchdog is on. It restarts this computer if the system freezes.'],
].map(([name,title,state,reason])=>({id:`os.${name}`,title,state,reason,help:`https://www.anima.ing/support#os-${name}`}))};
const consoleBridge={
 answer:{connect:f=>callbacks.answer=text=>{fixture.pending--;f(text);}},locked:{connect:f=>callbacks.locked=f},telemetryChanged:{connect:f=>callbacks.telemetry=f},hardwareChanged:{connect:f=>callbacks.hardware=f},
 hostname(done){done(fixture.lockHostname??'anima-node-demo');},
 telemetry(){
  const original={batteries:[{name:'Battery',percent:82,state:'Discharging'}],cpu:7,memoryTotal:16*1024**3,memoryUsed:3*1024**3,uptime:3900,remoteConnections:{rdp:0,vnc:0}};
  callbacks.telemetry(JSON.stringify(fixture.telemetrySnapshot===undefined?original:fixture.telemetrySnapshot));
  callbacks.hardware(JSON.stringify(fixture.hardwareReport===undefined?null:fixture.hardwareReport));
 },
 lock(){callbacks.locked();},
 screenOff(){fixture.screenOff++;callbacks.locked();},
 terminal(){fixture.terminalOpened=true;},
 applicationTerminal(container,name,user){fixture.terminalTarget={container,name,user};},
 request(text){fixture.pending++;const r=JSON.parse(text);fixture.calls.push(r.op);let value={};
 if(r.op==='unlock')value={operations:fixture.operations??{}};
 if(r.op==='status')value=machine();
 if(r.op==='data-volumes')value=fixture.dataVolumes??[];
 if(r.op==='remote-disconnect')value={transportRestarted:true};
 if(['remote-access-status','remote-access-set','remote-access-retry-defaults'].includes(r.op)){
  if(r.op==='remote-access-retry-defaults'){
   if(fixture.remoteConfigured===false)fixture.remotePorts=[22,3389,5900];
   fixture.remoteConfigured=true;fixture.remoteOrigin='managed-defaults';
  }
  fixture.remotePorts??=[22,3389,5900];
  if(r.op==='remote-access-set'){fixture.remotePorts=fixture.remotePorts.filter(port=>port!==r.args.port);if(r.args.enabled)fixture.remotePorts.push(r.args.port);}
  value={schema:1,origin:fixture.remoteOrigin??'managed-defaults',configured:fixture.remoteConfigured??true,protocols:[['SSH',22],['RDP',3389],['VNC',5900]].map(([name,port])=>{
   const localCheck=fixture.remoteChecks?.[name]??'responding';
   return {name,port,enabled:fixture.remotePorts.includes(port),listening:localCheck!=='unavailable',localCheck};
  })};
 }
 if(r.op==='work-admission')value=fixture.workAdmission===undefined?(fixture.drain?'draining':'clear'):fixture.workAdmission;
 if(r.op==='workloads')value={runtime:'docker',scope:'system',dockerAvailable:true,hosting:fixture.hosting,workAdmission:fixture.workAdmission===undefined?(fixture.drain?'draining':'clear'):fixture.workAdmission,containers:fixture.containers||[],managed:{admissionReconciled:true,workspaces:{entries:fixture.workspaces||[{workspace:'00000000-0000-4000-8000-000000000001',generation:1,phase:'running',resources:{memory_bytes:1073741824,cpu_millis:500,tasks:128},storageBytes:2147483648,storageUsageBytes:134217728}],truncated:false},builds:{entries:fixture.builds||[],truncated:false}}};
 if(r.op==='activity')value={actions:fixture.actions===undefined?{entries:[{action:'Hold new work',account:'admin',outcome:'Accepted',atMs:1795518000001}],complete:true}:fixture.actions,system:[{service:'Private link',transition:'Started',atMs:1795518000000}],builds:{entries:fixture.builds||[],truncated:false}};
 if(['home','drives','usage'].includes(r.op))value=fixture[r.op]===undefined?quietServer[r.op]:fixture[r.op];
 const backup=fixture.answerBackup?.(r.op,r.args)??fixture.answerFolders?.(r.op,r.args)??fixture.answerSharing?.(r.op,r.args)??fixture.answerDrives?.(r.op,r.args);if(backup)value=backup.value;
 if(r.op==='code-attention')value=fixture.attention??{entries:[],complete:true};
 if(r.op==='migration-accounts')value={accounts:[{uid:1000,user:'admin',defaultStorageDetected:true}],complete:false,note:'Synthetic standard-storage inventory.'};
 if(r.op==='migration-inventory')value=fixture.migration||{uid:1000,user:'admin',runtimeContext:{rootless:true,storage:{root:'/home/admin/.local/share/containers/storage',volumes:'/home/admin/.local/share/containers/storage/volumes',driver:'overlay'},idMappings:{uidmap:[{container_id:0,host_id:1000,size:1},{container_id:1,host_id:100000,size:65536}],gidmap:[{container_id:0,host_id:100,size:1},{container_id:1,host_id:100000,size:65536}]}},containers:[],volumes:[],networks:[{name:'example-internal',driver:'bridge',internal:true,dnsEnabled:true,subnets:[{subnet:'10.78.0.0/24',gateway:'10.78.0.1'}]}],startup:{quadlets:[{name:'workshop.container',path:'/home/admin/.config/containers/systemd/workshop.container',unit:'workshop.service'}],units:[{name:'workshop.service',enablement:'generated',evidence:'quadlet'}]},remaining:['Application-consistent backup','Owner-authorized cutover and health verification']};
 if(r.op==='maintenance-impact')value={drain:fixture.drain||null,updateWindowEndsAt:fixture.updateWindowEndsAt??null,reservations:0,sourceInProgress:fixture.sourceInProgress===true,runningDocker:fixture.runningDocker??1,legacyRunning:false,hostingClear:true,pendingTransition:false,ready:fixture.runningDocker===0&&fixture.sourceInProgress!==true};
 if(r.op==='maintenance-drain-begin')value=fixture.drain={schema:1,id:'0190a000-0000-7000-8002-000000000003'};
 if(r.op==='maintenance-drain-cancel'){fixture.cancelledDrain=r.args.id;fixture.drain=null;value={released:true};}
 if(r.op==='workload-terminal-target')value={container:r.args.container,name:'workshop-web',service:'web',user:'1010:1010'};
 if(r.op==='workload-details'){
  fixture.detailsTarget=r.args.container;
  const container=fixture.containers?.find(row=>row.id===r.args.container);
  value=fixture.containerDetails??{container:r.args.container,name:container?.name,state:container?.state,
   health:null,networks:[],mounts:[]};
 }
 if(r.op==='workload-logs'){
  fixture.logRequest=r.args;
  value={container:r.args.container,stdout:fixture.logOutput??'Synthetic preview output',
   stderr:fixture.logErrors??'',tail:r.args.lines??200};
 }
 if(r.op==='workload-build-logs'){
  fixture.buildLogRequest=r.args;
  value={attempt:r.args.attempt,program:'railpack',stage:'detecting',finished:true,
   stdout:'<em data-fake-log>detecting project</em>',stderr:'No supported provider found'};
 }
 if(r.op==='sign-in-poll')value={signedIn:fixture.signedIn,email:'preview@example.test'};
 if(r.op==='scan')value=fixture.scan;
 if(r.op==='radio-on')fixture.radio='enabled';
 if(r.op==='connect')fixture.connections.push(r.args);
 if(r.op==='enroll')fixture.enrolled=true;
 if(r.op==='enroll-selfhost'||r.op==='enroll-install'){fixture.enrollments.push(r.args);fixture.enrolled=true;}
 if(r.op==='displays')value=fixture.displays??[{name:'Virtual-1',rotation:'normal'}];
 if(r.op==='rotate')value={revertSeconds:15};
 if(r.op==='rotate'&&fixture.displays){
  fixture.rotationRequest=r.args;
  const display=fixture.displays.find(output=>output.name===r.args.output);
  fixture.preview={display,previous:display.rotation};
  display.rotation=r.args.rotation;
 }
 if(r.op==='keep-rotation')delete fixture.preview;
 if(r.op==='revert'&&fixture.preview){
  fixture.preview.display.rotation=fixture.preview.previous;
  delete fixture.preview;
 }
 if(r.op==='update-status')value=fixture.download?{phase:'idle',operation:{phase:'downloading',bytes:120000000,totalBytes:900000000}}:fixture.updateState??{phase:'idle'};
 if(r.op==='update-status'&&fixture.download&&fixture.holdUpdateStatus){
  fixture.holdUpdateStatus=false;
  fixture.deliverUpdateStatus=()=>callbacks.answer(JSON.stringify({id:r.id,ok:true,value}));
  return;
 }
 if(r.op==='update-activate'||r.op==='update-rollback')fixture.updateApproval={operation:r.op,...r.args};
 if(r.op==='update-schedule-activation'){
  fixture.windowApproval=r.args;
  value=fixture.updateState.activationWindow={id:'0190a000-0000-7000-8002-000000000007',
   version:fixture.updateState.version,startsAt:r.args.startsAt,endsAt:r.args.endsAt,phase:'scheduled',pausesNewWork:true};
 }
 if(r.op==='update-cancel-activation'){
  fixture.windowCancellation=r.args;
  value=fixture.updateState.activationWindow={...fixture.updateState.activationWindow,phase:'cancelled',pausesNewWork:false};
 }
 if(r.op==='update-check')value={available:true,release:{version:'preview-next',bytes:900000000},state:{phase:'idle'}};
 if(r.op==='update-download'){
  fixture.download=true;
  setTimeout(()=>{
   fixture.download=false;
   fixture.updateState={phase:'staged',version:'preview-next',review:{activate:'e'.repeat(64)}};
   callbacks.answer(JSON.stringify({id:r.id,ok:true,value:fixture.updateState}));
  },fixture.downloadDelay??2500);
  return;
 }
 if(r.op==='diagnostics')value={monitoring:'inactive',private_link:'unknown',network:'Ethernet connected'};
  if(r.op==='machine-check')value=fixture.machineReport;
 const failed=r.op==='machine-check'&&fixture.failMachineCheck||!!backup?.error||r.op==='home'&&fixture.failHome||['drives','usage'].includes(r.op)&&fixture.failDrives||r.op==='unlock'&&fixture.failUnlock||r.op==='data-volumes'&&fixture.failDataVolumes||r.op==='scan'&&fixture.failScan||r.op==='work-admission'&&fixture.failWorkAdmission||r.op==='workloads'&&fixture.failWorkloads||r.op==='workload-logs'&&fixture.failLog||r.op==='remote-access-status'&&fixture.failRemoteCheck||r.op==='workload-build-logs'&&fixture.failBuildLog;
 const delay=backup?.delay??(r.op==='scan'?fixture.scanDelay:r.op==='status'?(fixture.statusDelay||20):r.op==='workloads'?(fixture.workloadDelay||20):r.op==='workload-logs'?(fixture.logDelay||20):20);
 setTimeout(()=>callbacks.answer(JSON.stringify({id:r.id,ok:!failed,value,error:backup?.error??'The local request could not finish.',code:backup?.code})),delay);
 }};
window.qt={webChannelTransport:{}};
window.QWebChannel=function(transport,ready){ready({objects:{console:consoleBridge}});};
