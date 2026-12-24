import type { RemoteProtocol } from '../../../api';
import type { SessionTunnel } from '../../../tunnel/guacamole/tunnel';
import type { QualityFeed } from '../../../tunnel/quality/watch';
import type { Size } from '../../display';

/** Asks the gateway of `client` for a picture of a size, where that is safe. */
export function sizeRequest(client: SessionTunnel['client'], protocol: RemoteProtocol, quality: QualityFeed | undefined): (size: Size) => void {
  return (size) => {
    // Only Anima's gateway gives its lag. It draws the picture for the new size, but guacd would change the
    // resolution of a VNC device.
    const draws = protocol === 'RDP' || quality?.numbers().gatewayRoundTripMs !== undefined;
    if (draws) client.sendSize(size.width, size.height);
  };
}
