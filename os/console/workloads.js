/* Presentation only: authenticated native requests own runtime access. */
window.AnimaWorkloads=(()=>{
 const {action,choice,empty,html,notice,pageHeader,row,section,trusted}=AnimaParts;
 const views=[['all','All workloads'],['containers','Docker containers'],['workspaces','Managed workspaces'],['builds','Builds']];
 const management=[['all','All containers'],['managed','Managed by Anima'],['discovered','Discovered'],['unavailable','Records unavailable']];
 const states={running:'Running',preparing:'Preparing',prepared:'Prepared',starting:'Starting',stopping:'Stopping',stopped:'Stopped',created:'Created',restarting:'Restarting',paused:'Paused',exited:'Exited',dead:'Dead',removing:'Removing',launching:'Launching',cancelling:'Cancelling',cancelled:'Cancelled',failed:'Failed',verified:'Artifact verified',deleting:'Removing storage',unknown:'Unknown or needs reconciliation'};
 const healthLabels={unhealthy:'Unhealthy',starting:'Health check starting',healthy:'Healthy'};
 const healthChoices=[['all','All health states'],...Object.entries(healthLabels)];
 const choices={view:views,state:[['all','All states'],...Object.entries(states)],health:healthChoices,management};
 const initialFilters=()=>({view:'all',state:'all',health:'all',management:'all'});
 let filters=initialFilters(),inventoryReading;
 const connect=(call,changed)=>{inventoryReading=AnimaReading.create({call,op:'workloads',keepOnFailure:true,notifyStart:true,changed});};
 const clear=()=>{inventoryReading.clear();filters=initialFilters();};
 function selectFilter(filter,value){
  if(!Object.hasOwn(choices,filter)||!choices[filter].some(([key])=>key===value))return false;
  filters[filter]=value;return true;
 }
 const stateKey=state=>Object.hasOwn(states,state)?state:'unknown';
 const includes=kind=>filters.view==='all'||filters.view===kind;
 const matchesState=state=>filters.state==='all'||stateKey(state)===filters.state;
 const containerManagement=row=>row.applicationRecordUnavailable?'unavailable':row.application?'managed':'discovered';
 function visibleContainer(row){
  return matchesState(row.state)&&(filters.health==='all'||row.health===filters.health)
   &&(filters.management==='all'||containerManagement(row)===filters.management);
 }
 function filteredReceipts(data){
  if(!data||filters.state==='all')return data;
  return {...data,entries:data.entries.filter(entry=>matchesState(entry.phase)),filtered:true};
 }
 function limits(resources){
  if(!resources)return 'Resource limits unavailable';
  return `Limits · ${Math.ceil(resources.memory_bytes/1048576)} MiB · ${resources.cpu_millis/1000} CPU · ${resources.tasks} tasks`;
 }
 function managedCounters(entry){
  if(entry.usage){
   const {cpuMicros,memoryBytes,tasks}=entry.usage;
   return `Usage · CPU time ${(cpuMicros/1e6).toFixed(2)} s · Memory ${(memoryBytes/1048576).toLocaleString(undefined,{maximumFractionDigits:2})} MiB · Tasks ${tasks}`;
  }
  return entry.usage===null&&['running','starting','stopping','launching','cancelling','unknown'].includes(entry.phase)
   ? 'Live usage unavailable' : '';
 }
 function workspaceStorage(entry){
  if(!(entry.storageBytes>0))return '';
  const format=amount=>amount.toLocaleString(undefined,{maximumFractionDigits:2});
  const quota=`Storage quota ${format(entry.storageBytes/1073741824)} GiB`;
  if(entry.storageUsageBytes===undefined)return quota;
  if(entry.storageUsageBytes===null)return `Storage use unavailable · ${quota}`;
  const bytes=entry.storageUsageBytes;
  const value=bytes>0&&bytes<1048576?`${format(Math.ceil(bytes/1024))} KiB`:`${format(bytes/1048576)} MiB`;
  return `Storage used ${value} · ${quota}`;
 }
 function recorded(heading,data,kind){
  if(!data)return section({title:heading,children:notice({tone:'warning',title:'Recorded state is unavailable. This does not mean this computer is idle.'})});
  const rows=data.entries.map(entry=>{
   const id=kind==='Build'?entry.attempt:entry.workspace;
   const detail=kind==='Build'?`${entry.strategy==='dockerfile'?'Dockerfile':entry.strategy==='railpack'?'Railpack':'Strategy pending'} · workspace ${entry.workspace.slice(0,8)}`:`Generation ${entry.generation}`;
   const facts=[detail,managedCounters(entry),limits(entry.resources),kind==='Workspace'?workspaceStorage(entry):'',kind==='Build'?buildProgress(entry):''].filter(Boolean);
   const logs=kind==='Build'?action({label:'Logs',action:'workload-build-logs',glyph:null,data:{attempt:id},ariaLabel:`Logs for build ${id.slice(0,8)}`}):'';
   return row({title:`${kind} ${id.slice(0,8)}`,hint:id,details:facts,value:states[stateKey(entry.phase)],actions:[logs]});
  });
  const none=`No ${data.filtered?'matching':'recorded'} ${kind==='Build'?'builds':'workspaces'}.`;
  const limited=data.truncated?notice({title:'Showing a limited inventory. Additional receipts are not shown.'}):'';
  return section({title:heading,children:[rows.length?rows:empty({title:none}),limited]});
 }
 function buildProgress(entry){
  if(entry.workerProgressAvailable===false)return 'Build progress unavailable';
  const progress=entry.workerProgress;
  if(entry.strategy==='railpack'&&progress?.failed===true&&progress.stage==='detecting')
   return 'Railpack could not prepare this project. Open Logs for the reason.';
  const stage=AnimaLogs.buildStage(progress?.stage);
  if(!stage)return '';
  return `${progress.failed?'Worker reported failure':'Last worker stage'}: ${stage}`;
 }
 const builds=data=>recorded('Builds',data,'Build');
 function containerRow(container){
  const {id,name,state,status,service,image,ports}=container;
  const health=Object.hasOwn(healthLabels,container.health)?container.health:'';
  const control=(label,name_,data)=>action({label,action:name_,glyph:null,data,ariaLabel:`${label} for ${name}`});
  const terminal=state==='running'&&containerManagement(container)==='managed'?control('Terminal','workload-terminal-target',{container:id}):'';
  return row({title:name,details:[service?`${service} · ${image}`:image,ports||'No published ports'],value:status,
   valueAttributes:{'data-container-health':health},
   actions:[control('Details','workload-details',{container:id}),control('Logs','workload-logs',{container:id,name}),terminal]});
 }
 function hostingStatus(observation){
  if(!observation)return '';
  const {setup,service,socket}=observation;
  const retry='sudo systemctl start anima-applications.service';
  let title='Local Hosting status unavailable', detail='Refresh Workloads to check again.', command;
  if(setup==='not-configured'){
   title='Hosting setup required';
   detail='Enable managed deployments from the administration terminal.';
   command='sudo anima-enable-hosting --enable';
  }else if(setup==='pairing-retained'){
   title='Restore Hosting settings';
   detail='This computer still has its saved pairing. Restore the local settings before starting the service.';
  }else if(setup==='settings-saved'){
   switch(service){
    case 'failed': case 'inactive':
     title=service==='failed'?'Hosting service failed':'Hosting service stopped';
     detail='The settings are saved. Resolve any service error, then start the service.';
     command=retry;
     break;
    case 'active':
     title=socket===true?'Local applications service running':'Local applications socket unavailable';
     detail=socket===true?'This computer can run applications. Deploy them from Hosting in the Anima app.':'Refresh Workloads. If the socket is still unavailable, check the service journal.';
     break;
    case 'activating': case 'deactivating':
     title=service==='activating'?'Hosting service is starting':'Hosting service is stopping';
     break;
   }
  }
  const next=command?html`<p><code>${command}</code></p>${action({label:'Open administration terminal',action:'terminal'})}`:'';
  return section({title:'Hosting',attributes:{'data-hosting-status':true},children:html`<p><strong>${title}</strong></p><p>${detail}</p>${next}`});
 }
 function dockerContainers(inventory){
  const heading='System Docker';
  if(inventory.dockerAvailable===false)return section({title:heading,children:notice({tone:'warning',title:'Docker is unavailable. Container state is unknown.'})});
  if(!inventory.containers.length)return section({title:heading,children:empty({title:'No system Docker containers yet.'})});
  const projects=new Map(),standalone=[];
  for(const container of inventory.containers){
   if(!container.project){standalone.push(container);continue;}
   if(!projects.has(container.project))projects.set(container.project,[]);
   projects.get(container.project).push(container);
  }
  const rows=containers=>containers.filter(visibleContainer).map(containerRow);
  const grouped=[...projects].map(([project,containers])=>{
   const visible=rows(containers);
   if(!visible.length)return '';
   const running=containers.filter(container=>container.state==='running').length;
   const unhealthy=containers.filter(container=>container.health==='unhealthy').length;
   const warning=unhealthy?html` · <strong data-unhealthy-count>${unhealthy} unhealthy</strong>`:'';
   return html`<section class="workload-project" data-compose-project><h4>${project}</h4><p>${running} of ${containers.length} running${warning}</p>${applicationLabel(containers)}${visible}</section>`;
  });
  const standaloneRows=rows(standalone);
  const projectList=grouped.some(Boolean)?html`<section class="workload-groups"><h3>Compose projects</h3>${grouped}</section>`:'';
  const other=standaloneRows.length?html`<section class="workload-groups" data-standalone-containers><h3>Standalone containers</h3>${standaloneRows}</section>`:'';
  return section({title:heading,children:[projectList,other,projectList||other?'':empty({title:'No containers match these filters.'})]});
 }
 function applicationLabel(containers){
  const application=containers[0].application;
  if(application&&containers.every(container=>container.application===application)){
   return html`<p data-application-id>Managed by Anima · Application ID <code>${application}</code></p>`;
  }
  if(containers.some(container=>container.applicationRecordUnavailable))return html`<p>Application records unavailable</p>`;
  if(containers.some(container=>container.application))return html`<p>Some containers match the Anima deployment</p>`;
  return '';
 }
 function stateChoices(inventory){
  const seen=new Set(['all',filters.state]);
  if(includes('containers')&&inventory.dockerAvailable!==false)for(const row of inventory.containers)seen.add(stateKey(row.state));
  for(const kind of ['workspaces','builds']){
   if(includes(kind))for(const row of inventory.managed?.[kind]?.entries||[])seen.add(stateKey(row.phase));
  }
  return choices.state.filter(([key])=>seen.has(key));
 }
 const select=(filter,label,options)=>choice({label,id:'workload-'+filter,options,selected:filters[filter],data:{workloadFilter:filter},inline:true});
 function freshness(observedAt,failed){
  const warning=failed?notice({tone:'warning',title:'Refresh failed. Showing the last successful read.',live:true}):'';
  const time=observedAt.toLocaleTimeString([], {hour:'numeric',minute:'2-digit',second:'2-digit'});
  return html`${warning}<p class="workloads-read">Last read <time data-workloads-read datetime="${observedAt.toISOString()}">${time}</time></p>`;
 }
 const noEntries=data=>data?.entries?.length===0;
 const inventoryEmpty=inventory=>inventory.dockerAvailable!==false&&!inventory.containers.length
  &&noEntries(inventory.managed?.workspaces)&&noEntries(inventory.managed?.builds);
 function render(){
  const {value:inventory,loading,failed,observedAt}=inventoryReading;
  const heading=pageHeader({title:'Workloads',detail:'Docker containers, managed workspaces and builds on this computer.'});
  const refresh=action({label:loading?'Refreshing…':'Refresh',action:'workloads-refresh',glyph:null,busy:loading});
  if(!inventory)return html`${heading}${failed?[notice({tone:'warning',title:'Workload information is unavailable.',live:true}),refresh]:AnimaParts.loading({label:'Reading workloads…'})}`;
  const observedEmpty=inventoryEmpty(inventory);
  const dockerFilters=includes('containers')?[select('health','Health',healthChoices),select('management','Docker ownership',management)]:'';
  const filterControls=observedEmpty?'':html`${select('view','View',views)}${select('state','State',stateChoices(inventory))}${dockerFilters}`;
  const toolbar=html`<div class="workloads-toolbar actions">${filterControls}<span class="workloads-commands">${refresh}${action({label:'Legacy Podman inventory',action:'migration-accounts',glyph:null,tone:'quiet'})}</span></div>`;
  const previous=inventory.managed?.admissionReconciled===false?'reconciling':null;
  const observed=Object.hasOwn(inventory,'workAdmission')?inventory.workAdmission:previous;
  const admission=filters.view==='containers'?'':trusted(AnimaWorkAdmission.render(failed?null:observed));
  if(observedEmpty)return html`${heading}${toolbar}${freshness(observedAt,failed)}${admission}${hostingStatus(inventory.hosting)}${section({title:'No workloads yet',children:empty({title:'Applications you deploy from Anima appear here.'})})}`;
  return html`${heading}${toolbar}${freshness(observedAt,failed)}${admission}${includes('containers')?[hostingStatus(inventory.hosting),dockerContainers(inventory)]:''}${includes('workspaces')?recorded('Managed workspaces',filteredReceipts(inventory.managed?.workspaces),'Workspace'):''}${includes('builds')?builds(filteredReceipts(inventory.managed?.builds)):''}${notice({title:'Open Code for coding sessions and Hosting for deployments. Workspace and build states come from their most recent local records. CPU time is cumulative for the running group.'})}`;
 }
 function legacyContext(context){
  if(!context)return notice({tone:'warning',title:'Runtime storage and ownership mappings are unavailable. Do not copy workload data yet.'});
  const storage=context.storage;
  const location=storage?html`<h3>Runtime storage</h3><p>${storage.driver} · ${storage.root}</p><p>Volumes: ${storage.volumes}</p>`:notice({tone:'warning',title:'Runtime storage is unavailable.'});
  if(context.rootless===false)return html`${location}<p>No outer rootless namespace. Review each container’s ownership mappings before copying data.</p>`;
  const mappings=['uidmap','gidmap'].map(kind=>{
   const ranges=context.idMappings?.[kind];
   const who=kind==='uidmap'?'User':'Group';
   if(!ranges?.length)return notice({tone:'warning',title:`${who} ownership mappings are unavailable. Do not copy workload data yet.`});
   return html`<h4>${who} IDs</h4>${ranges.map(range=>html`<p>Runtime ${range.container_id} → host ${range.host_id} · ${range.size} ${range.size===1?'ID':'IDs'}</p>`)}`;
  });
  return html`${location}<details><summary>Runtime ownership mappings</summary>${mappings}<p>These describe the outer runtime namespace. Container mappings must also be applied before restoring file ownership.</p></details>`;
 }
 function legacyStartup(startup){
  const evidence={quadlet:'Quadlet definition',container_label:'Container label',name_pattern:'Podman naming pattern'};
  const quadlets=startup?.quadlets?.map(entry=>row({title:entry.name,details:[entry.path,entry.unit||'Generated service unknown']}));
  const units=startup?.units?.map(entry=>row({title:entry.name,details:evidence[entry.evidence]||'Startup candidate',value:entry.enablement}));
  const missing=(listed,none,unavailable)=>listed?.length?listed:listed?html`<p>${none}</p>`:notice({tone:'warning',title:unavailable});
  return html`<h3>Startup candidates</h3><p>Verify which units start this workload before cutover. Check external automation separately.</p><h4>Quadlet definitions</h4>${missing(quadlets,'No Quadlet definitions reported.','Quadlet inventory is unavailable.')}<h4>systemd units</h4>${missing(units,'No startup candidates reported by systemd.','Systemd startup inventory is unavailable.')}`;
 }
 function legacyContainer(container){
  const unit=container.systemdUnitHint?`Reported unit: ${container.systemdUnitHint}`:'';
  const removal=container.autoRemove===true?html`Removes on stop. Use <code>anima-applications capture-source</code> before stopping.`:'';
  const mounts=container.mounts.map(mount=>`${mount.type}: ${mount.source} → ${mount.destination} · ${mount.writable?'writable':'read only'}`);
  return row({title:container.name,details:[`${container.imageName} · ${container.status}`,unit,removal,...mounts]});
 }
 function legacy(report){
  const listing=(items,none)=>items?.length?items:html`<p>${none}</p>`;
  const containers=report.containers.map(legacyContainer);
  const volumes=report.volumes.map(volume=>row({title:volume.name,details:`${volume.driver} · ${volume.mountpoint}`}));
  const networks=report.networks?.map(network=>row({title:network.name,
   details:[`${network.driver} · ${network.internal?'Internal':'External routing'} · DNS ${network.dnsEnabled?'enabled':'disabled'}`,
    ...(network.subnets||[]).map(subnet=>`${subnet.subnet}${subnet.gateway?` · gateway ${subnet.gateway}`:''}`)]}));
  return html`<p>Account ${report.user} · UID ${report.uid}. Read-only inventory. Originals remain in Podman.</p>${legacyContext(report.runtimeContext)}<h3>Containers</h3>${listing(containers,'No containers reported.')}<h3>Named volumes</h3>${listing(volumes,'No volumes reported.')}<h3>Networks</h3>${networks?listing(networks,'No networks reported.'):html`<p>Network inventory is unavailable.</p>`}${legacyStartup(report.startup)}<h3>Before cutover</h3><ul>${report.remaining.map(item=>html`<li>${item}</li>`)}</ul>${notice({title:'Review the workload before stopping it or copying live application data.'})}`;
 }
 function containerResources(resources){
  const {usage,limits}=resources??{};
  const sample=usage?html` · CPU ${usage.cpuPercent}% · Memory ${usage.memory} · Tasks ${usage.tasks}`:' unavailable';
  if(!limits)return html`<h3>Resources</h3><p><strong>Current sample</strong>${sample}</p><p>Docker configuration unavailable.</p>`;
  const cpu=limits.cpuMillis===null?'CPU quota unset':`CPU ${limits.cpuMillis/1000}`;
  const cpuSet=limits.cpuSet?` · CPU set ${limits.cpuSet}`:'';
  const memory=limits.memoryBytes===null?'Memory limit unset'
   :`Memory ${(limits.memoryBytes/1048576).toLocaleString(undefined,{maximumFractionDigits:2})} MiB`;
  const tasks=limits.tasks===null?'Task limit unset':`Tasks ${limits.tasks}`;
  return html`<h3>Resources</h3><p><strong>Current sample</strong>${sample}</p><p><strong>Docker configuration</strong> · ${cpu}${cpuSet} · ${memory} · ${tasks}</p>`;
 }
 function detailsBody(result){
  const health=Object.hasOwn(healthLabels,result.health)?healthLabels[result.health]:null;
  const networks=result.networks.map(name=>html`<li>${name}</li>`);
  const mounts=result.mounts.map(({name,kind,destination,writable})=>{
   const label=name||({bind:'Bind mount',tmpfs:'Temporary filesystem',volume:'Volume'}[kind]??kind);
   return html`<li>${label} → <code>${destination}</code> · ${writable?'Read/write':'Read-only'}</li>`;
  });
  const list=(items,none)=>items.length?html`<ul>${items}</ul>`:html`<p>${none}</p>`;
  return html`<div class="container-details"><p><strong>${result.name}</strong></p><p>${states[stateKey(result.state)]} · ${health??(result.health===null?'No health check configured':'Health status unavailable')}</p>${containerResources(result.resources)}<h3>Attached networks</h3>${list(networks,'No attached networks reported.')}<h3>Storage mounts</h3>${list(mounts,'No storage mounts reported.')}</div>`;
 }
 function dialogs({call,dialog,active,open}){
  const close=action({label:'Close',action:'close'});
  async function review(container){
   const target=await dialog.guard(call('workload-terminal-target',{container}),{active});
   if(target===dialog.superseded)return;
   const confirm=action({label:'Open terminal',action:'application-terminal-open',tone:'primary',glyph:null,data:{container:target.container,name:target.name,user:target.user}});
   dialog.modal('Open application terminal?',html`<p>${target.name} · ${target.service} · account ${target.user}</p><p>Enter the local administrator password in the terminal to continue.</p>`,html`${action({label:'Cancel',action:'close'})}${confirm}`);
  }
  async function details(container){
   const result=await dialog.guard(call('workload-details',{container}),{active});
   if(result===dialog.superseded)return;
   dialog.modal('Container details',detailsBody(result),close);
  }
  return (name,{container,name:label,user,attempt})=>{
   if(name==='workload-terminal-target')return review(container);
   if(name==='workload-logs'&&active()){AnimaLogs.container({container,name:label,call,dialog});return true;}
   if(name==='workload-build-logs'&&active()){AnimaLogs.build({attempt,call,dialog});return true;}
   if(name==='workload-details')return details(container);
   if(name==='application-terminal-open'&&active()){open(container,label,user);dialog.close(true);return true;}
   return null;
  };
 }
 return {connect,clear,refresh:()=>inventoryReading.refresh(),render,selectFilter,builds,legacy,dialogs};
})();
