/* Only the authenticated session supplies activity. Keep it out of the lock screen. */
window.AnimaActivity=(()=>{
 const {escape}=AnimaPresentation;
 let sawWaiting=false,attention,activity;
 const sameJson=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 /* call reads; attentionChanged runs when the waiting-session read settles with a new value. */
 function connect(call,attentionChanged){
  const waiting=AnimaReading.create({call,op:'code-attention',equal:sameJson,changed(){
   const next=waiting.value;
   if(next?.complete||next?.entries.length)sawWaiting=next.entries.length>0;
   attentionChanged();
  }});
  attention=waiting;
  activity=AnimaReading.create({call,op:'activity'});
 }
 function clear(){
  attention.clear();activity.clear();
  sawWaiting=false;
 }
 const refreshAttention=()=>attention.refresh();
 function waitingLabel(count){
  return count===1?'1 coding session is waiting for a response':count+' coding sessions are waiting for a response';
 }
 function overview(pageLink){
  const total=attention.value?.entries.reduce((sum,entry)=>sum+entry.waitingThreads,0);
  if(!total&&!sawWaiting)return '';
  const detail=total
   ? waitingLabel(total)+(attention.value.complete?'':' · Some workspaces could not be checked')
   : 'A previous check found a waiting session · Current status unavailable';
  return '<div class="notice">'+pageLink('Activity','Needs you',detail)+'</div>';
 }
 function updateAttention(page,pageLink){
  const summary=page.querySelector('.page-content [data-attention-overview]');
  const details=page.querySelector('.page-content [data-attention-details]');
  if(summary)summary.innerHTML=overview(pageLink);
  if(details)details.innerHTML=attentionDetails();
 }
 function attentionDetails(){
  const heading='<h2>Needs you</h2>',observed=attention.value;
  if(observed===undefined)return heading+'<p role="status">Checking for coding sessions that need a response…</p>';
  if(observed===null)return heading+'<p class="notice warning" role="status">Coding session status is unavailable.</p>';
  const rows=observed.entries.map(entry=>`<div class="row"><div class="row-title"><div><strong title="${escape(entry.workspace)}">Workspace ${escape(entry.workspace.slice(0,8))}</strong><small>Generation ${escape(entry.generation)}</small></div></div><span class="value">${waitingLabel(entry.waitingThreads)}</span></div>`).join('');
  const instructions=rows?'<p>Open Code in an Anima app to review the requests.</p>':'';
  const availability=observed.complete
   ? (rows?'':'<p class="empty-state">No coding sessions are waiting for a response.</p>')
   : '<p class="notice warning" role="status">Some coding sessions could not be checked.</p>';
  return heading+instructions+rows+availability;
 }
 const refresh=()=>activity.refresh();
 function timeLabel(atMs){
  const date=new Date(atMs);
  return atMs>0&&Number.isFinite(date.getTime())?`<time class="value" datetime="${date.toISOString()}">${escape(date.toLocaleString())}</time>`:'';
 }
 function eventRow(event){
  return `<div class="row"><div class="row-title"><div><strong>${escape(event.service)}</strong><small>${escape(event.transition)}</small></div></div>${timeLabel(event.atMs)}</div>`;
 }
 function actionHistory(history){
  if(!history)return '<p class="notice warning" role="status">Local action history is unavailable.</p>';
  const rows=history.entries.map(entry=>`<div class="row"><div class="row-title"><div><strong>${escape(entry.action)}</strong><small>${escape(entry.account)} · ${escape(entry.outcome)}</small></div></div>${timeLabel(entry.atMs)}</div>`);
  const warning=history.complete?'':'<p class="notice warning" role="status">Some local actions could not be recorded.</p>';
  const previous=rows.length>5?'<details><summary>Older local actions</summary>'+rows.slice(5).join('')+'</details>':'';
  if(rows.length)return warning+rows.slice(0,5).join('')+previous;
  return warning+(history.complete?'<p class="empty-state">No recorded local actions.</p>':'');
 }
 function systemEvents(events){
  if(!events)return '<p class="notice warning" role="status">System events are unavailable.</p>';
  if(!events.length)return '<p class="empty-state">No recorded service events since boot.</p>';
  return events.map(event=>eventRow(event)).join('');
 }
 function render(button,pageLink){
  const heading='<h1 tabindex="-1">Activity</h1>';
  const refreshButton=button('Refresh','activity-refresh');
  const diagnostics=pageLink('Recovery','Diagnostics & recovery','Run local checks or review maintenance');
  const top=heading+refreshButton+'<section class="section" data-attention-details>'+attentionDetails()+'</section>';
  const snapshot=activity.value;
  if(snapshot===undefined)return top+'<p role="status">Reading activity…</p>'+diagnostics;
  if(snapshot===null)return top+'<p class="notice warning" role="status">Activity is unavailable.</p>'+diagnostics;
  return top+'<section class="section" data-action-history><h2>Local console actions</h2>'
   +actionHistory(snapshot.actions)+'</section><section class="section" data-service-events><h2>Service events since boot</h2>'
   +systemEvents(snapshot.system)+'</section><section class="section">'
   +AnimaWorkloads.builds(snapshot.builds)+'</section>'+diagnostics;
 }
 return {connect,clear,refresh,refreshAttention,overview,updateAttention,render};
})();
