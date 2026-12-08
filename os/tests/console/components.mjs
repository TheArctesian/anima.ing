// The shared console parts: escape by default, one guarded read, one stale-dialog guard (OS3-R19).
export async function checkComponents({js, assert}) {
 await assert(`(()=>{const {row,html,trusted,notice}=AnimaParts;
  const hostile='<img src=x onerror=alert(1)>';
  const markup=row({title:hostile,details:[hostile],value:hostile}).toString()+notice({title:hostile}).toString()+html\`<p>\${hostile}</p>\`;
  return !markup.includes('<img')&&markup.includes('&lt;img')&&html\`<b>\${trusted('<i>ok</i>')}</b>\`.toString()==='<b><i>ok</i></b>';
 })()`, 'Parts escape plain text by default and pass trusted markup through');
 await assert(`(()=>{const {action}=AnimaParts;
  const markup=action({label:'Go',action:'x',data:{protocol:'a"b'},busy:true,tone:'danger'}).toString();
  return markup.includes('class="danger"')&&markup.includes('aria-disabled="true"')&&markup.includes('data-protocol="a&quot;b"');
 })()`, 'An action escapes attribute values and marks a busy button');
 await js(`(async()=>{
  window.__reading={};
  let release,calls=0;
  const reading=AnimaReading.create({call:()=>{calls++;return new Promise(resolve=>{release=resolve;});},op:'x'});
  const first=reading.refresh();
  reading.clear();
  release('late');await first;
  window.__reading.afterClear=reading.value;
  const second=reading.refresh();release('fresh');await second;
  window.__reading.fresh=reading.value;
  const failing=AnimaReading.create({call:async()=>{throw Error('down');},op:'x'});
  await failing.refresh();
  window.__reading.failed=failing.value;
  const keeping=AnimaReading.create({call:async()=>{if(calls++>3)throw Error('down');return 'good';},op:'x',keepOnFailure:true});
  calls=0;await keeping.refresh();calls=9;await keeping.refresh();
  window.__reading.kept=[keeping.value,keeping.failed];
  window.__reading.done=true;
 })()`);
 await assert(`window.__reading?.done&&__reading.afterClear===undefined&&__reading.fresh==='fresh'&&__reading.failed===null&&__reading.kept[0]==='good'&&__reading.kept[1]===true`,
  'A guarded read drops a late reply after clear, reports failure as null and can keep the last good value');
 await js(`(async()=>{
  window.__guard={};
  const root=document.createElement('div');root.innerHTML='<div class="shell"><main></main></div><div class="overlay" hidden></div>';
  const shared=AnimaDialog.create({root,icon:()=>'',animate:async()=>{},reduced:()=>true,role:{},canDismiss:()=>true});
  let release;
  const pending=shared.guard(new Promise(resolve=>{release=resolve;}));
  shared.modal('Next','<p>Replaced</p>','');
  release('late');
  window.__guard.stale=(await pending)===shared.superseded;
  window.__guard.current=await shared.guard(Promise.resolve('now'));
  window.__guard.hidden=await shared.guard(Promise.reject(Error('late failure')).catch(()=>{throw Error('late failure');}),{active:()=>false});
  window.__guard.done=true;
 })().catch(error=>{window.__guard={error:String(error),done:true};})`);
 await assert(`window.__guard?.done&&window.__guard.stale===true&&window.__guard.current==='now'`,
  'A dialog guard resolves superseded when the dialog changed while the request ran: ' + 'stale replies never paint');
}
