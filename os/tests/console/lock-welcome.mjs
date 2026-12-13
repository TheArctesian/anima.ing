const dialogText = `document.querySelector('.lock-screen .dialog').textContent`;

export async function checkFirstRunLock({assert}) {
 await assert(`(()=>{const text=${dialogText};
  return text.includes('Local session locked')&&text.includes('Welcome to anima-node-demo. Enter the owner password you set during installation.')
   &&!text.includes('This computer keeps working.')&&!document.querySelector('.lock-screen [data-remote-connections]');})()`,
 'A node never seen enrolled welcomes the owner by hostname and hides the remote connection line');
}

export async function checkEnrolledLock({assert}) {
 await assert(`(()=>{const text=${dialogText};
  return text.includes('Local session locked')&&text.includes('This computer keeps working.')&&!text.includes('Welcome to')
   &&!!document.querySelector('.lock-screen [data-remote-connections]');})()`,
 'An enrolled node keeps the lock text and shows the remote connection line');
}
