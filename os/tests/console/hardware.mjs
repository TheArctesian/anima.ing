/* AOS-048: the console shows the start report of the hardware check, read only. */
export async function checkHardware({js,click,assert}){
 await click('nav [data-page=Overview]');
 await assert(`!document.querySelector('[data-hardware-overview] .notice')`,'AOS-048: no hardware report shows no hardware warning on Overview');
 await click('nav [data-page=Settings]');await click('main [data-page=Recovery]');
 await assert(`document.querySelector('[data-hardware-section]').textContent.includes('No hardware report')`,'AOS-048: a missing report is a plain line, not a crash');
 await js(`fixture.hardwareReport={installed:'amd-intel-nvidia',found:{set:'amd',profiles:['amd'],unsupported:[]},warnings:[{id:'os.hardware.profile-unused',reason:'The installed system has the intel profile, and no intel GPU is present. <b data-injected>Change</b> to the smaller system.'}]};consoleBridge.telemetry()`);
 await assert(`(()=>{const part=document.querySelector('[data-hardware-section]');const text=part.textContent;
  return text.includes('AMD + INTEL + NVIDIA')&&text.includes('GPUs found')&&text.includes('no intel GPU is present')&&text.includes('os.hardware.profile-unused')&&text.includes('not available yet')&&!part.querySelector('[data-injected]')&&!part.querySelector('button[data-action]');})()`,'AOS-048: Recovery shows the installed set, the found set, each reason with its id, and no change action');
 await click('nav [data-page=Overview]');
 await assert(`document.querySelector('[data-hardware-overview]').textContent.includes('hardware check has a warning')`,'AOS-048: Overview links to the hardware warning');
 await js(`fixture.hardwareReport={installed:'amd',found:{set:'amd-intel',profiles:['amd','intel'],unsupported:['Vendor 0x1234']},warnings:[{id:'os.hardware.profile-missing',reason:'The intel GPU has no profile.'},{id:'os.hardware.gpu-unsupported',reason:'A GPU of vendor 0x1234 has no profile.'}]};consoleBridge.telemetry()`);
 await assert(`document.querySelector('[data-hardware-overview]').textContent.includes('2 warnings')`,'AOS-048: Overview counts the warnings');
 await js(`fixture.hardwareReport=null;consoleBridge.telemetry()`);
 await assert(`!document.querySelector('[data-hardware-overview] .notice')`,'AOS-048: a report that becomes unreadable clears the warning');
}
