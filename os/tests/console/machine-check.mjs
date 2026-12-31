/* AOS-048: "Check this machine" shows the machine's own report, and never shows an unknown state as OK. */
const shown=`document.querySelector('[data-machine-report]')`;
export async function checkMachine({js,click,assert,shot}){
 await click('nav [data-page=Settings]');await click('main [data-page=Recovery]');
 await assert(`${shown}.textContent===''&&!fixture.calls.includes('machine-check')`,'AOS-048: the check starts only when the operator asks');
 await click('[data-action=machine-check]');
 await assert(`(()=>{const states=[...${shown}.querySelectorAll('[data-check-state]')].map(value=>value.dataset.checkState);
  return states.length===10&&states.join().startsWith('problem,could-not-check,could-not-check,ok')&&${shown}.textContent.includes('1 problem found. 2 could not be checked.');})()`,'AOS-048: problems come first, then the checks without an answer, and the summary counts both');
 await assert(`(()=>{const docker=${shown}.querySelector('[data-check="os.docker"]'),disk=${shown}.querySelector('[data-check="os.disk"]');
  return docker.textContent.includes('Docker stopped with an error')&&docker.textContent.includes('https://www.anima.ing/support#os-docker')&&!disk.textContent.includes('Help:');})()`,'AOS-048: a result that is not OK gives its reason and its help link');
 await js(`fixture.report=fixture.machineReport;fixture.machineReport={schema:1,checks:[{...fixture.report.checks[0],state:'ok',reason:'<b data-injected>Docker</b> runs.'}]}`);
 await click('[data-action=machine-check]');
 await assert(`${shown}.textContent.includes('All checks are OK.')&&!${shown}.querySelector('[data-injected]')`,'AOS-048: only a report without faults or gaps says that all is OK, and its text stays text');
 await js(`fixture.machineReport={schema:1,checks:[{...fixture.report.checks[0],state:'unheard-of'}]}`);
 await click('[data-action=machine-check]');
 await assert(`${shown}.textContent.includes('is not known')&&!${shown}.textContent.includes('OK')`,'AOS-048: a state that the page does not know is not shown as OK');
 await js(`fixture.machineReport=fixture.report;fixture.failMachineCheck=true`);
 await click('[data-action=machine-check]');
 await assert(`${shown}.textContent.includes('did not finish')&&!${shown}.querySelector('[data-check-state]')`,'AOS-048: a failed check replaces the earlier report');
 await shot('machine-check-failed','main [data-machine-report]');
 await js(`delete fixture.failMachineCheck`);
 await click('[data-action=machine-check]');
 await shot('machine-check');
 await js(`consoleBridge.lock();document.querySelector('[name=password]').value='synthetic';document.querySelector('#unlock-form').requestSubmit()`);
 await click('nav [data-page=Settings]');await click('main [data-page=Recovery]');
 await assert(`${shown}.textContent===''`,'AOS-048: a lock removes the report');
}
