/* Only the authenticated session supplies activity. Keep it out of the lock screen. */
window.AnimaActivity=(()=>{
 const {action,empty,html,notice,pageHeader,pageLink,reading,row,section}=AnimaParts;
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
 /* What the last read says about waiting sessions; the needs and the agents of Home both use it. */
 function waiting(){
  const count=attention.value?.entries.reduce((sum,entry)=>sum+entry.waitingThreads,0)??0;
  return {count,complete:attention.value?.complete===true,before:!count&&sawWaiting,reading:attention.value===undefined};
 }
 function overview(){
  const {count,complete,before}=waiting();
  if(before)return pageLink('Activity','A coding session may wait for you','Current status unavailable. See the last check');
  if(!count)return '';
  return pageLink('Activity',count===1?'A coding session waits for you':count+' coding sessions wait for you',
   complete?'Open Code in an Anima app to answer':'Some workspaces could not be checked. Open Code to answer');
 }
 function waitingLine(){
  const {count,complete,before,reading}=waiting();
  if(count)return count===1?'One waits for you.':count+' wait for you.';
  if(before)return 'One may wait for you.';
  if(reading)return 'Checking whether one waits for you…';
  return complete?'None waits for you.':'It is not known whether one waits for you.';
 }
 function updateAttention(page){
  const summary=page.querySelector('.page-content [data-attention-overview]');
  const details=page.querySelector('.page-content [data-attention-body]');
  if(summary)summary.innerHTML=overview();
  if(details)details.innerHTML=attentionBody();
 }
 function attentionBody(){
  return reading(attention,{
   loading:'Checking for coding sessions that need a response…',unavailable:'Coding session status is unavailable.',
   render(observed){
    const rows=observed.entries.map(entry=>row({title:`Workspace ${entry.workspace.slice(0,8)}`,details:`Generation ${entry.generation}`,
     value:waitingLabel(entry.waitingThreads),attributes:{'data-workspace':entry.workspace}}));
    const instructions=rows.length?html`<p>Open Code in an Anima app to review the requests.</p>`:'';
    const availability=observed.complete
     ? (rows.length?'':empty({title:'No coding sessions are waiting for a response.'}))
     : notice({tone:'warning',title:'Some coding sessions could not be checked.',live:true});
    return html`${instructions}${rows}${availability}`;
   }});
 }
 const refresh=()=>activity.refresh();
 function timeLabel(atMs){
  const date=new Date(atMs);
  return atMs>0&&Number.isFinite(date.getTime())?html`<time datetime="${date.toISOString()}">${date.toLocaleString()}</time>`:undefined;
 }
 const eventRow=event=>row({title:event.service,details:event.transition,value:timeLabel(event.atMs)});
 function actionHistory(history){
  if(!history)return notice({tone:'warning',title:'Local action history is unavailable.',live:true});
  const rows=history.entries.map(entry=>row({title:entry.action,details:`${entry.account} · ${entry.outcome}`,value:timeLabel(entry.atMs)}));
  const warning=history.complete?'':notice({tone:'warning',title:'Some local actions could not be recorded.',live:true});
  const previous=rows.length>5?html`<details><summary>Older local actions</summary>${rows.slice(5)}</details>`:'';
  if(rows.length)return html`${warning}${rows.slice(0,5)}${previous}`;
  return html`${warning}${history.complete?empty({title:'No recorded local actions.'}):''}`;
 }
 function systemEvents(events){
  if(!events)return notice({tone:'warning',title:'System events are unavailable.',live:true});
  if(!events.length)return empty({title:'No recorded service events since boot.'});
  return html`${events.map(eventRow)}`;
 }
 function render(){
  const diagnostics=pageLink('Recovery','Diagnostics & recovery','Run local checks or review maintenance');
  return html`${pageHeader({title:'Activity'})}${action({label:'Refresh',action:'activity-refresh'})}${
   section({title:'Needs you',attributes:{'data-attention-details':true},children:html`<div data-attention-body>${attentionBody()}</div>`})}${
   reading(activity,{loading:'Reading activity…',unavailable:'Activity is unavailable.',render:snapshot=>html`${
    section({title:'Local console actions',attributes:{'data-action-history':true},children:actionHistory(snapshot.actions)})}${
    section({title:'Service events since boot',attributes:{'data-service-events':true},children:systemEvents(snapshot.system)})}${
    AnimaWorkloads.builds(snapshot.builds)}`})}${diagnostics}`;
 }
 return {connect,clear,refresh,refreshAttention,waiting,overview,waitingLine,updateAttention,render};
})();
