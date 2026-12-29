/** Follow the latest message or keep a focused patch clear of a late composer. */
export function followEnd(history: HTMLElement, transcript: HTMLElement, readingLatest: () => boolean): () => void {
  let height = history.clientHeight;
  let bottom = history.scrollHeight - height;
  const resize = new ResizeObserver(() => {
    const previous = bottom;
    const previousHeight = height;
    height = history.clientHeight;
    bottom = history.scrollHeight - height;
    // A late composer can cover a focused earlier patch. Move only the transcript,
    // and only when the patch was in view before the available height shrank.
    const focused = history.querySelector('pre:focus');
    if (focused && height < previousHeight) {
      const rect = focused.getBoundingClientRect();
      const top = rect.top - history.getBoundingClientRect().top;
      const end = top + rect.height;
      if (top >= 0 && end <= previousHeight + 1 && end > height && rect.height <= height) {
        history.scrollTop += Math.ceil(end - height);
        return;
      }
    }
    if (bottom > previous && readingLatest() && history.scrollTop >= previous - 1) {
      history.scrollTop = bottom;
    }
  });
  resize.observe(history);
  resize.observe(transcript);
  return () => resize.disconnect();
}
