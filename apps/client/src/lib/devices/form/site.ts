/** A site the client creates with a device when the hub has none for it yet (VPN-001, VPN-002). */
export interface NewSite {
  name: string;
  subnet: string;
}

/** The VPN address range (NET-001): computers reached by their VPN address share one site. */
export const VPN_SITE: NewSite = { name: 'VPN', subnet: '100.64.0.0/10' };

/** The address range of the built-in link (HMD-044): the computers of a hosted hub share one site. */
export const LINK_SITE: NewSite = { name: 'Link', subnet: 'fd41:4e49:4d41::/48' };
