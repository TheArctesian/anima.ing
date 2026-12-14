// Only refresh confirmed Android controls while their view is visible.
// A background read never retries a command or blocks a user action.
export function watchAndroidStatus(refresh: () => void) {
  const read = () => {
    if (!document.hidden) refresh();
  };
  const timer = window.setInterval(read, 5000);
  document.addEventListener('visibilitychange', read);
  return () => {
    window.clearInterval(timer);
    document.removeEventListener('visibilitychange', read);
  };
}
