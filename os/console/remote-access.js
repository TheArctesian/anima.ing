window.AnimaRemoteAccess=(()=>{
 const {action,busy,html,row}=AnimaParts;
 const descriptions={
  'legacy-preserved':'Your previous choices have been preserved. Enable VNC here when you want to add it.',
  'managed-defaults':'New installations allow SSH, RDP and VNC over the private link.',
  'pending-defaults':'Default setup is incomplete. Retry setup or save your own access choices here.',
 };
 const observations={
  'unavailable':'Service unavailable',
  'no-reply':'Service did not respond in time',
  'unexpected':'Unexpected protocol or security settings',
  'responding':'Local protocol check passed',
 };
 function protocolStatus(protocol,configured){
  if(!configured)return 'Private access setup pending';
  if(!protocol.enabled)return 'Private access off';
  return observations[protocol.localCheck]??(protocol.listening?'Service listening':'Service unavailable');
 }
 const protocolGlyph={SSH:'terminal',RDP:'screen',VNC:'screen'};
 function render(access,connectionText){
  const summary=descriptions[access.origin]??'These are your saved private access choices.';
  const protocols=access.protocols.map(protocol=>{
   const label=protocol.enabled?'Disable':'Enable';
   const control=action({label,action:'remote-access-select',glyph:null,ariaLabel:`${label} ${protocol.name}`,
    data:{protocol:protocol.name,port:protocol.port,enabled:String(!protocol.enabled)}});
   return row({title:protocol.name,details:protocolStatus(protocol,access.configured),value:control,glyph:protocolGlyph[protocol.name]??'activity'});
  });
  const retry=access.origin==='pending-defaults'?action({label:'Retry default setup',action:'remote-access-retry-defaults',glyph:null}):'';
  const disconnect=protocol=>action({label:`Disconnect ${protocol} clients`,action:'remote-disconnect-confirm',glyph:null,data:{protocol}});
  return html`<p>${summary}</p>${retry}${protocols}<p>${connectionText}</p><div class="actions">${disconnect('RDP')}${disconnect('VNC')}</div><p>Open a session from an Anima app to verify private-link access and sign-in. Disabling a protocol disconnects its private-link sessions and blocks new connections.</p>`;
 }
 function checks({root,call,dialog,connectionText}){
  function panel(monitoring){
   const current=root.querySelector('.dialog [data-remote-access-results]')?.closest('.dialog');
   if(current)return current;
   const title=monitoring?'Connection details':'Private remote access';
   const enrollment=monitoring?[row({title:'Enrollment',details:'Saved on this computer',value:'Saved',glyph:'activity'}),
    row({title:'Monitoring',details:'Local process state',value:monitoring,glyph:'activity'})]:'';
   return dialog.modal(title,html`${enrollment}<p data-remote-check role="status"></p><div data-remote-access-results aria-live="polite"></div>`,
    html`${action({label:'Check again',action:'remote-access-status'})}${action({label:'Done',action:'close',tone:'primary',glyph:'checkmark'})}`);
  }
  return async ({access,monitoring,retryDefaults=false}={})=>{
   const view=panel(monitoring);
   const results=view.querySelector('[data-remote-access-results]');
   const message=view.querySelector('[data-remote-check]');
   const check=view.querySelector('[data-action=remote-access-status]');
   if(check.getAttribute('aria-disabled')==='true')return;
   const release=busy(check);
   message.textContent=retryDefaults?'Retrying private access setup…':'Checking local services…';
   try{
    const report=await dialog.guard(access??(retryDefaults?call('remote-access-retry-defaults',{confirmed:true}):call('remote-access-status')));
    if(report===dialog.superseded)return;
    const focus=results.contains(document.activeElement)?document.activeElement.dataset:null;
    results.innerHTML=render(report,connectionText());
    message.textContent='';
    if(focus){
     const replacement=[...results.querySelectorAll('button')].find(button=>
      button.dataset.action===focus.action&&button.dataset.protocol===focus.protocol);
     (replacement||check).focus({preventScroll:true});
    }
   }catch(error){
    message.textContent=error.message+(results.firstElementChild?' Showing the previous observation.':'');
   }finally{
    release();
   }
  };
 }
 function connectionIndicator(root){
  let graphicalConnections=null;
  function remoteConnectionText(){
   if(!graphicalConnections)return 'Remote connection status unavailable';
   const {rdp,vnc}=graphicalConnections;
   return rdp+vnc?`${rdp} RDP · ${vnc} VNC connections`:'No remote connections observed';
  }
  function showConnectionStatus(value){
   graphicalConnections=value||null;
   for(const element of root.querySelectorAll('[data-remote-connections]')){
    element.textContent=remoteConnectionText();
    element.dataset.active=String(Boolean(value&&(value.rdp+value.vnc)));
   }
  }
  root.querySelector('.header-status').insertAdjacentHTML('beforeend','<span class="remote-connections" data-remote-connections role="status" title="Established graphical transport connections. This does not prove authentication or identify who controls the shared console.">Remote connection status unavailable</span>');
  return {remoteConnectionText,showConnectionStatus};
 }
 return {checks,connectionIndicator};
})();
