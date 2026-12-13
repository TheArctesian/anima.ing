/* Show password: a check box with data-reveal-password shows or hides the password field of its form. */
document.querySelector('#anima-console').addEventListener('change',e=>{
 if(!e.target.matches('[data-reveal-password]'))return;
 const field=e.target.form?.elements.password;
 if(field)field.type=e.target.checked?'text':'password';
});
