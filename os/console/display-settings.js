window.AnimaDisplaySettings = {
  create({call, draw, active}) {
    const {action, choice, html, notice, pageHeader, reading, section} = AnimaParts;
    const directions = {
      normal: 'Landscape',
      left: 'Portrait left',
      right: 'Portrait right',
      inverted: 'Landscape flipped',
    };
    let selected;
    const displays = AnimaReading.create({call, op: 'displays', supersede: true, changed() {
      const outputs = displays.value;
      if (!outputs?.some(output => output.name === selected)) selected = outputs?.[0]?.name;
      if (active()) {
        draw();
        reset();
      }
    }});

    function clear() {
      displays.clear();
      selected = undefined;
    }

    function reset() {
      document.getElementById('display-form')?.reset();
    }

    function select(name) {
      if (!active() || !displays.value?.some(output => output.name === name)) return;
      selected = name;
      draw();
    }

    async function preview(form, dialog) {
      const reading = displays.generation;
      const {output, rotation} = form.elements;
      const {revertSeconds} = await call('rotate', {output: output.value, rotation: rotation.value});
      if (reading !== displays.generation || !active()) return;
      dialog.modal('Keep these display settings?', html`<p id="revert-count">Reverting in ${revertSeconds} seconds.</p>`,
        html`${action({label: 'Revert', action: 'revert'})}${action({label: 'Keep settings', action: 'keep-rotation', tone: 'primary'})}`);
      dialog.revertCountdown(Date.now() + revertSeconds * 1000, reset);
    }

    function orientationForm() {
      return reading(displays, {
        loading: 'Reading displays…', empty: 'No configurable display is available.',
        unavailable: 'Display information is unavailable. Return to Settings and try again.',
        render(outputs) {
          const current = outputs.find(output => output.name === selected);
          return html`<form id="display-form">
            ${choice({label: 'Display', name: 'output', options: outputs.map(({name}) => [name, name]), selected})}
            ${choice({label: 'Orientation', name: 'rotation', options: Object.entries(directions), selected: current.rotation})}
            ${action({label: 'Apply display settings', tone: 'primary', glyph: 'checkmark', submit: true})}
          </form>${notice({title: 'Unconfirmed changes revert after 15 seconds. Confirmed orientation is saved for future boots.'})}`;
        },
      });
    }

    function render(motionChoice) {
      const motion = choice({label: 'Interface motion', id: 'motion-choice', selected: motionChoice,
        options: [['system', 'Follow system'], ['reduced', 'Reduced motion']]});
      return html`${pageHeader({title: 'Display & accessibility', detail: 'Keep this screen readable without interrupting background services.',
        back: {label: 'Settings', action: 'settings-back'}})}${orientationForm()}${motion}${section({title: 'Screen power', children: [
        html`<p>Turn the screen off and lock this console. Press a key, move the mouse or touch the screen to wake it. Background services keep running.</p>`,
        action({label: 'Turn screen off', action: 'screen-off'})]})}`;
    }

    return {clear, preview, refresh: displays.refresh, render, select};
  },
};
