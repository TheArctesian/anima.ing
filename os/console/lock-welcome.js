/* The lock screen words. The session is locked before it can say whether this computer is enrolled,
   so the console keeps the last status it saw; a computer it has never seen unlocked is a first run. */
window.AnimaLockWelcome=(()=>{
const {html}=AnimaParts;
const KEY='enrolled';
let hostname='';
const firstRun=()=>localStorage.getItem(KEY)!=='1';
const summary=()=>firstRun()?`Welcome to ${hostname||'this computer'}. Enter the owner password you set during installation.`:'This computer keeps working.';
const remoteLine=text=>firstRun()?'':html`<p class="remote-connections" data-remote-connections role="status">${text}</p>`;
function showSummary(){
 const element=document.querySelector('.lock-summary');
 if(element)element.textContent=summary();
}
function remember(state){
 localStorage.setItem(KEY,state?.enrolled?'1':'0');
 if(state?.hostname)hostname=state.hostname;
}
function nameComputer(name){
 if(name)hostname=name;
 showSummary();
}
const enrolled=()=>!firstRun();
return {enrolled,summary,remoteLine,remember,nameComputer};
})();
