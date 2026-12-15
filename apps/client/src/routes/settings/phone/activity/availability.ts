import type { RunnerReport } from '$lib/desktop/runner/report';

export function availabilityHint(report?: RunnerReport) {
  if (report && !report.foreground) return 'Bring Anima to the foreground, then enable jobs again.';
  if (report?.lowPowerMode) return 'Turn off Low Power Mode, then enable jobs again.';
  if (report && ['serious', 'critical'].includes(report.thermal)) return 'Let this device cool down before enabling jobs again.';
  return 'Jobs are off. Keep Anima open and check the paired hub connection before trying again.';
}
