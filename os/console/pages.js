window.AnimaPages = {
  create({main, animate, reduced, role}) {
    let page;
    let markup;

    function clear() {
      main.getAnimations({subtree: true}).forEach(animation => animation.cancel());
      main.replaceChildren();
      page = markup = undefined;
    }

    function restoreFocus(content, previous) {
      const attributes = ['id', 'name', 'data-action', 'data-page', 'data-container', 'data-attempt', 'data-app', 'data-key', 'data-files-place'];
      const identity = attributes.flatMap(attribute => previous.hasAttribute(attribute)
        ? [`[${attribute}="${CSS.escape(previous.getAttribute(attribute))}"]`] : []).join('');
      if (!identity && !previous.matches('h1,summary')) return;
      // Several links can open one page: the same place in the list is the same link.
      const selector = previous.localName + identity;
      const matches = content.querySelectorAll(selector);
      // A button that changed its action, as Pause does, is still the button of the same thing.
      const target = matches[place(selector, previous)] ?? matches[0]
        ?? (previous.dataset.key === undefined ? null : content.querySelector(`button[data-key="${CSS.escape(previous.dataset.key)}"]`) ?? content.querySelector('h1'));
      target?.focus({preventScroll: true});
    }

    const place = (selector, element) => [...element.closest('.page-content').querySelectorAll(selector)].indexOf(element);

    function show(destination, html) {
      const navigating = destination !== page;
      if (!navigating && html === markup) return;
      const previous = main.querySelector('.page-content');
      const focused = previous?.contains(document.activeElement) ? document.activeElement : null;
      const scroll = navigating ? 0 : main.scrollTop;
      const expanded = !navigating && previous?.querySelector('details')?.open;
      page = destination;
      markup = html;

      const content = document.createElement('div');
      content.className = 'page-content';
      content.innerHTML = html;
      if (navigating) main.querySelector('.page-outgoing')?.remove();
      if (previous && navigating && !reduced()) {
        const opacity = getComputedStyle(previous).opacity;
        previous.getAnimations().forEach(animation => animation.cancel());
        previous.className = 'page-outgoing';
        previous.inert = true;
        previous.setAttribute('aria-hidden', 'true');
        previous.querySelectorAll('[id]').forEach(element => element.removeAttribute('id'));
        animate(previous, [{opacity}, {opacity: 0}], role.fast).then(() => previous.remove());
        animate(content, [{opacity: 0}, {opacity: 1}]);
        main.append(content);
      } else if (previous) {
        previous.replaceWith(content);
      } else {
        main.append(content);
      }

      const details = content.querySelector('details');
      if (expanded && details) details.open = true;
      main.scrollTop = scroll;
      if (!navigating && focused) restoreFocus(content, focused);
    }

    return {clear, show};
  },
};
