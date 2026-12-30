/* Whether this computer belongs to an Anima account, and the one next step. */
window.AnimaConnection=(()=>{
 const {action,html}=AnimaParts;
 const button=(label,name,tone)=>action({label,action:name,tone});
 const monitoring=value=>({active:'Running',inactive:'Stopped',failed:'Needs attention',activating:'Starting',deactivating:'Stopping',unknown:'Unavailable'}[value]||'Not yet checked');
 function panel({state,signedIn,email}){
 if(state?.enrolled)return html`<section class="connection"><div><h2>Enrollment saved</h2><p>Monitoring is ${monitoring(state.daemon).toLowerCase()}. Hub reachability has not been verified.</p></div>${button('Connection details','connection-details')}</section>`;
 if(signedIn)return html`<section class="connection"><div><h2>Add this computer</h2><p>Signed in as ${email}. Add ${state?.hostname||'this computer'} to your account’s hub.</p></div><div class="actions">${button('Add this computer','add-computer','primary')}${button('Use another account','switch-account')}</div></section><p class="hint">This connects monitoring, SSH and remote desktop through your private hub. Remote sessions require your admin credentials and the hub’s access permissions.</p>`;
 return html`<section class="connection"><div><h2>Connect this computer to Anima</h2><p>Sign in with your Anima account. You confirm before this computer is added.</p></div><div class="actions">${button('Sign in to Anima','sign-in','primary')}${button('Use your own hub','selfhost','quiet')}</div></section>`;
}
 return {monitoring,panel};
})();
