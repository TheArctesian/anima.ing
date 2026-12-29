const { location, sessionStorage, history, document, fetch } = globalThis;
const token = location.hash.slice(1) || sessionStorage.getItem('session');
history.replaceState(null, '', '/');
if (token) sessionStorage.setItem('session', token);
const panel = document.querySelector('#panel');
const alert = document.querySelector('#error');
const statusLine = document.querySelector('#message');
const retry = document.querySelector('button');
function element(tag, value) {
  const node = document.createElement(tag);
  node.textContent = value;
  return node;
}
function row(id, title, detail, checked) {
  const label = document.createElement('label');
  const copy = document.createElement('span');
  copy.append(element('strong', title), element('small', detail));
  const toggle = document.createElement('input');
  toggle.type = 'checkbox';
  toggle.role = 'switch';
  toggle.id = id;
  toggle.checked = checked;
  toggle.setAttribute('aria-label', title);
  toggle.onchange = () => refresh({ id, enabled: toggle.checked });
  label.append(copy, toggle);
  panel.append(label);
}
async function refresh(change) {
  for (const box of panel.querySelectorAll('input')) box.disabled = true;
  retry.hidden = true;
  alert.textContent = '';
  statusLine.textContent = change ? 'Saving…' : 'Loading machines…';
  try {
    const response = await fetch('/account', { method: 'POST', headers: {
      'Content-Type': 'application/json', 'X-Session': token }, body: JSON.stringify(change || {}) });
    if (!response.ok) throw new Error();
    const result = await response.json();
    panel.replaceChildren();
    row('account', 'Use my Macs for builds', 'Includes new eligible Macs. Turning this off stops local attempts and keeps your exclusions.', result.enabled);
    panel.append(element('h2', 'Included machines'));
    if (!result.hosts.length) panel.append(element('p', 'No compatible Macs found.'));
    for (const host of result.hosts) row(host.id, host.name, host.reason, host.included);
    if (change) document.getElementById(change.id)?.focus();
    statusLine.textContent = change ? 'Saved' : '';
  } catch {
    panel.replaceChildren();
    statusLine.textContent = '';
    alert.textContent = 'Could not verify the settings. Check your Anima login and reload the account.';
    retry.hidden = false;
  }
}
retry.onclick = () => refresh();
void refresh();
