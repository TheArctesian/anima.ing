//! A temporary element-picking reference stored in the captured document's isolated world.

use tauri::Webview;
use uuid::Uuid;

use super::evaluate::evaluate;

pub(super) async fn mark(view: &Webview, ticket: Uuid) -> bool {
    evaluate(view, mark_script(ticket)).await.unwrap_or(false)
}

pub(super) async fn present(view: &Webview, ticket: Uuid) -> bool {
    let check = predicate(ticket);
    evaluate(view, format!("(() => {check} ? 'true' : 'false')()"))
        .await
        .unwrap_or(false)
}

pub(super) fn predicate(ticket: Uuid) -> String {
    format!(
        r"(() => {{
          const stamp = globalThis.__animaPreviewCapture;
          return !!stamp && stamp.id === '{ticket}' && !stamp.abort.signal.aborted
            && performance.now() < stamp.expires && location.href === stamp.url
            && innerWidth === stamp.width && innerHeight === stamp.height
            && scrollX === stamp.x && scrollY === stamp.y
            && !document.getAnimations().some(animation => animation.pending || animation.playState === 'running');
        }})()"
    )
}

fn mark_script(ticket: Uuid) -> String {
    format!(
        r"(() => {{
          globalThis.__animaPreviewCapture?.abort.abort();
          if (document.getAnimations().some(animation => animation.pending || animation.playState === 'running')) return 'false';
          const abort = new AbortController();
          const watch = new MutationObserver(() => abort.abort());
          abort.signal.addEventListener('abort', () => watch.disconnect(), {{ once: true }});
          watch.observe(document, {{ attributes: true, childList: true, characterData: true, subtree: true }});
          const options = {{ signal: abort.signal, capture: true }};
          addEventListener('scroll', () => abort.abort(), options);
          addEventListener('resize', () => abort.abort(), options);
          addEventListener('pagehide', () => abort.abort(), options);
          addEventListener('animationstart', () => abort.abort(), options);
          addEventListener('transitionrun', () => abort.abort(), options);
          const life = 30_000;
          const timer = setTimeout(() => abort.abort(), life);
          abort.signal.addEventListener('abort', () => clearTimeout(timer), {{ once: true }});
          globalThis.__animaPreviewCapture = {{
            id: '{ticket}', abort, expires: performance.now() + life, url: location.href,
            width: innerWidth, height: innerHeight, x: scrollX, y: scrollY,
          }};
          return 'true';
        }})()"
    )
}
