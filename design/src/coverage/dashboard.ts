import { type Candidate, measures } from './register.ts';

function escape(text: string): string {
  return text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
}

export function dashboard(rows: Candidate[], sha: string, scenarios: number, dynamic: number): string {
  const byPhase = [...new Set(rows.map(row => row.phase))].sort();
  const counts = (items: Candidate[]) => measures.map(key => '<td>' + items.filter(item => item[key]).length + ' / ' + items.length + '</td>').join('');
  const header = measures.map(key => '<th>' + key + '</th>').join('');
  const groups = byPhase.map(id => '<tr><th>' + id + '</th>' + counts(rows.filter(row => row.phase === id)) + '</tr>').join('');
  const list = rows.map(row => {
    const pending = measures.filter(key => !row[key]).join(', ');
    return '<tr><td>' + row.phase + '</td><td>' + escape(row.path) + '</td><td>' + escape(row.kind) + '</td><td>' + (pending || 'Evidence recorded') + '</td></tr>';
  }).join('');
  return `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Anima.ing design coverage</title>
<style>
:root{color-scheme:light dark;--ink:light-dark(#1d2024,#e6e7e9);--bg:light-dark(#eeeff1,#16181b);--panel:light-dark(white,#23262b);--line:light-dark(#e3e5e8,#41464e);--accent:light-dark(#2e6e80,#88c0d0)}
body{margin:4vw auto;padding:0 4vw;max-width:1150px;font:15px/1.55 system-ui;background:var(--bg);color:var(--ink)}
h1,h2{font-weight:550}small,th{color:var(--accent)}section{border-radius:12px;background:var(--panel);overflow:auto}
table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums;font-size:14px}
td,th{text-align:left;padding:8px 14px;border-bottom:1px solid var(--line);overflow-wrap:anywhere;min-width:75px}
th{text-transform:capitalize}input{background:var(--panel);font:inherit;padding:9px 12px;border:1px solid var(--line);border-radius:8px;margin:0 0 1rem}
</style>
<main><small>ANIMA.ING · DS-00</small><h1>Design coverage</h1><p>Source <code>${escape(sha)}</code></p>
<p>${rows.length} candidate surfaces · ${scenarios} scenario declarations · ${dynamic} dynamic or unresolved declarations</p>
<p>Each column counts surfaces with evidence at this commit. An unreviewed file stays in the denominator. A declaration alone earns no credit.</p>
<section><table><thead><tr><th>Phase</th>${header}</tr></thead><tbody><tr><th>Total</th>${counts(rows)}</tr>${groups}</tbody></table></section>
<h2>Inventory</h2><label>Filter <input type="search" placeholder="Path, phase or check"></label>
<section><table><thead><tr><th>Phase</th><th>Surface</th><th>Kind</th><th>Pending checks</th></tr></thead><tbody id="list">${list}</tbody></table></section></main>
<script>document.querySelector('input').oninput=e=>{const q=e.target.value.toLowerCase();for(const r of document.querySelector('#list').rows)r.hidden=!r.textContent.toLowerCase().includes(q)}</script></html>`;
}
