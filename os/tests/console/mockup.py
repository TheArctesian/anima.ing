"""Build the synthetic design reference from the same console presentation files."""
import base64
import json
import re
from pathlib import Path

root = Path(__file__).resolve().parents[3]
source = root / 'os/console'
html = (source / 'index.html').read_text()
start = html.index('<meta http-equiv="Content-Security-Policy"')
html = html[:start] + html[html.index('>', start) + 1:]
html = html.replace('<title>Anima</title>', '<title>Anima OS · synthetic graphical preview</title>')
for name in re.findall(r'<link rel="stylesheet" href="([^"]+)">', html):
    html = html.replace(f'<link rel="stylesheet" href="{name}">', '<style>\n' + (source / name).read_text() + '\n</style>')
wordmark = base64.b64encode((source.parent / 'branding/wordmark.svg').read_bytes()).decode()
html = html.replace('src="wordmark.svg"', 'src="data:image/svg+xml;base64,' + wordmark + '"')
fixture = Path(__file__).with_name('fixture.js').read_text()
for name, crate in [('backupSamples', 'anima-os-backup'), ('sessionSamples', 'anima-os-session')]:
    samples = {path.stem: json.loads(path.read_text()) for path in sorted((root / 'crates' / crate / 'samples').glob('*.json'))}
    fixture += f'\nfixture.{name}={json.dumps(samples)};\n'
fixture += Path(__file__).with_name('backups-fixture.js').read_text()
fixture += Path(__file__).with_name('folders-fixture.js').read_text()
fixture += Path(__file__).with_name('sharing-fixture.js').read_text()
fixture += '\nfixture.operations=' + Path(__file__).with_name('operations.json').read_text() + ';\n'
fixture += "\nfixture.scan=[{device:'wlan0',bssid:'00:11:22:33:44:01',ssid:'Workshop',signal:'91',security:'WPA3'},{device:'wlan0',bssid:'00:11:22:33:44:02',ssid:'Guest',signal:'64',security:'--'}];\nsetTimeout(()=>{fixture.signedIn=true;document.querySelector('[name=password]').value='preview';document.querySelector('#unlock-form').requestSubmit();},100);\n"
fixture += """
fixture.builds=[{attempt:'a7320a3c-0000-4000-8000-000000000001',workspace:'abc12345-0000-4000-8000-000000000001',
 phase:'failed',strategy:'railpack',workerProgress:{schema:1,stage:'detecting',failed:true}}];
fixture.useBackups('healthy');
fixture.useFolders('busy');
fixture.useSharing('on');
fixture.sharing.passwordCodes=[...'k7mw-9hqx-t3ra-vd5n'].map(letter=>letter.charCodeAt(0));
for(const part of [fixture.backups.plan,fixture.backups.status])part.notCovered[0].names=['films','notes','photos','recorder','workshop-web'];
fixture.busyServer();
fixture.hosting={setup:'settings-saved',service:'active',socket:true};
"""
html = html.replace('<script src="qrc:///qtwebchannel/qwebchannel.js"></script>', '<script>\n' + fixture + '</script>')
for name in re.findall(r'<script src="([^"/]+\.js)"></script>', html):
    html = html.replace(f'<script src="{name}"></script>', '<script>\n' + (source / name).read_text() + '</script>')
hero = base64.b64encode((source.parent / 'branding/hero.png').read_bytes()).decode()
html = html.replace('src="hero.png"', 'src="data:image/png;base64,' + hero + '"')
html = html.replace('Local session · admin', 'Design preview · synthetic data')
(root / 'docs/mockup/anima-os-console.html').write_text(html + '\n')
