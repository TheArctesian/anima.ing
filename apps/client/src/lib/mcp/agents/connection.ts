export type ConnectionReport =
  | { readonly state: 'ready'; readonly tools: number }
  | { readonly state: 'signed_out' | 'unavailable' | 'failed' | 'invalid_protocol' | 'timed_out' };

export function connectionWords(report: ConnectionReport): string {
  switch (report.state) {
    case 'ready': return report.tools === 1 ? 'MCP connected. 1 tool available.' : `MCP connected. ${String(report.tools)} tools available.`;
    case 'signed_out': return 'MCP could not sign in. Sign in to Anima.ing, then check again.';
    case 'unavailable': return 'The hub or key store is unavailable. Check the hub connection and unlock the desktop key store, then check again.';
    case 'failed': return 'MCP could not start. Run anima mcp in a terminal on this computer to see the cause.';
    case 'invalid_protocol': return 'MCP did not answer correctly. Update the command line tool, then check again.';
    case 'timed_out': return 'The MCP connection check timed out. Check the hub and key store, then try again.';
  }
}
