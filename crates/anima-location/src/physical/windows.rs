//! Fixed system cmdlets only. No scope, addresses or user input on the command line.
const QUERY: &str = r"
$ErrorActionPreference = 'Stop'
function PhysicalRoute {
    $routes = @(Get-NetRoute -AddressFamily IPv4 -PolicyStore ActiveStore |
        Where-Object { $_.DestinationPrefix -match '/[01]$' })
    if ($routes.Count -ne 1 -or $routes[0].DestinationPrefix -ne '0.0.0.0/0') { exit 1 }
    return $routes[0]
}
$r = PhysicalRoute
$nic = @(Get-NetAdapter -Physical | Where-Object { $_.ifIndex -eq $r.InterfaceIndex })
if ($nic.Count -ne 1 -or $nic[0].Virtual -or !$nic[0].HardwareInterface -or
    $nic[0].Status -ne 'Up' -or $nic[0].ifType -notin 6,71 -or
    $nic[0].PnPDeviceID -notmatch '^(PCI|USB)\\' -or
    $nic[0].InterfaceDescription -match 'virtual|vmware|virtio|hyper-v|xen|vpn|tunnel') { exit 1 }
$n = @(Get-NetNeighbor -AddressFamily IPv4 -InterfaceIndex $r.InterfaceIndex -IPAddress $r.NextHop)
if ($n.Count -ne 1 -or $n[0].State -ne 'Reachable') { exit 1 }
$current = PhysicalRoute
if ($current.NextHop -ne $r.NextHop -or $current.InterfaceIndex -ne $r.InterfaceIndex) { exit 1 }
Write-Output $r.NextHop
Write-Output $n[0].LinkLayerAddress
";

pub(super) async fn gateway() -> Option<String> {
    let root = std::path::PathBuf::from(std::env::var_os("SystemRoot")?);
    if !root.is_absolute() {
        return None;
    }
    let path = root.join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let output = super::command(
        &path,
        &[
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            QUERY,
        ],
    )
    .await?;
    let mut lines = output.lines();
    let router = lines.next()?.parse::<std::net::Ipv4Addr>().ok()?;
    let address = lines.next()?;
    (router.is_private() && lines.next().is_none()).then(|| address.to_owned())
}
