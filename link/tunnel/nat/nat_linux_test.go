package nat_test

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// The network of these tests is made of network namespaces, one process in each:
//
//	device - its NAT - the relay (the internet) - the NAT of the hub - hub
const (
	natPartEnv   = "ANIMA_TEST_NAT_PART"
	natRuleEnv   = "ANIMA_TEST_NAT_OF_DEVICE"
	natFolderEnv = "ANIMA_TEST_NAT_FOLDER"
	natPortEnv   = "ANIMA_TEST_NAT_HUB_PORT"

	relayAddress = "198.51.100.1"
	openPort     = 41641

	// easyNAT keeps the port of a computer for each address that it sends to; hardNAT takes a new random one for each.
	easyNAT = "masquerade"
	hardNAT = "masquerade fully-random"
)

// site is one side of the network: a NAT and the computer behind it.
type site struct{ name, outside, inside, gateway string }

var (
	deviceSite = site{"device", "198.51.100.2", "192.168.1.2", "192.168.1.1"}
	hubSite    = site{"hub", "198.51.100.6", "10.0.0.2", "10.0.0.1"}
)

func TestMain(m *testing.M) { testbed.Main(m) }

func TestDRS001ADeviceBehindAHardNATNeedsTheOpenPortOfTheHubForADirectPath(t *testing.T) {
	for _, network := range []struct {
		name, deviceNAT string
		hubPort         uint16
		want            tunnel.PathKind
	}{
		{"a hard NAT and the open port", hardNAT, openPort, tunnel.PathDirect},
		{"a hard NAT and a random port", hardNAT, 0, tunnel.PathRelayed},
		{"an easy NAT and a random port", easyNAT, 0, tunnel.PathDirect},
	} {
		t.Run(network.name, func(t *testing.T) {
			if path := pathBetweenNATs(t, network.deviceNAT, network.hubPort); path != string(network.want) {
				t.Errorf("the path is %q, want %q", path, network.want)
			}
		})
	}
}

// pathBetweenNATs starts the network in namespaces of its own and gives the path that the device got.
func pathBetweenNATs(t *testing.T, deviceNAT string, hubPort uint16) string {
	t.Helper()
	for _, program := range []string{"ip", "nft"} {
		if _, err := exec.LookPath(program); err != nil {
			t.Skipf("the network of this test needs the program %s: %v", program, err)
		}
	}
	folder := t.TempDir()
	network := natPart(t.Context(), "network", folder, syscall.CLONE_NEWUSER)
	network.SysProcAttr.UidMappings = []syscall.SysProcIDMap{{ContainerID: 0, HostID: os.Getuid(), Size: 1}}
	network.SysProcAttr.GidMappings = []syscall.SysProcIDMap{{ContainerID: 0, HostID: os.Getgid(), Size: 1}}
	network.Env = append(network.Env, natRuleEnv+"="+deviceNAT, fmt.Sprintf("%s=%d", natPortEnv, hubPort))
	output, err := network.CombinedOutput()
	refused := func(reason string) bool { return strings.Contains(string(output), reason) }
	if errors.Is(err, fs.ErrPermission) || refused("Operation not permitted") || refused("read-only file system") {
		t.Skipf("this computer does not let a test make a network: %v\n%s", err, output)
	}
	if err != nil {
		t.Fatalf("the network: %v\n%s", err, output)
	}
	path, err := os.ReadFile(filepath.Join(folder, "path"))
	if err != nil {
		t.Fatalf("the device gave no path: %v\n%s", err, output)
	}
	return string(path)
}

// natPart is this test program again, as one part of the network in a network namespace of its own.
func natPart(ctx context.Context, part, folder string, flags uintptr) *exec.Cmd {
	command := exec.CommandContext(ctx, "/proc/self/exe", "-test.run=^TestPartOfTheNATNetwork$", "-test.timeout=2m")
	command.Env = append(os.Environ(), natPartEnv+"="+part, natFolderEnv+"="+folder)
	command.SysProcAttr = &syscall.SysProcAttr{Cloneflags: flags | syscall.CLONE_NEWNET, Pdeathsig: syscall.SIGKILL}
	return command
}

// TestPartOfTheNATNetwork is no test of its own: the tests above start it as each part of the network.
func TestPartOfTheNATNetwork(t *testing.T) {
	folder := os.Getenv(natFolderEnv)
	switch os.Getenv(natPartEnv) {
	case "network":
		runInternet(t, folder)
	case "nat-device":
		runNAT(t, folder, deviceSite, os.Getenv(natRuleEnv))
	case "nat-hub":
		runNAT(t, folder, hubSite, easyNAT)
	case "hub":
		runHubPart(t, folder)
	case "device":
		runDevicePart(t, folder)
	default:
		t.Skip("a part of the network of the NAT tests")
	}
}

func runInternet(t *testing.T, folder string) {
	system(t, "ip link set lo up")
	forwardPackets(t)
	for _, side := range []site{hubSite, deviceSite} {
		// The same address on each cable: the relay answers a question about the address of a computer from it.
		startBehind(t, folder, "nat-"+side.name, cable{side.name, relayAddress + " peer " + side.outside})
	}
	relay, err := json.Marshal(testbed.StartRelayAt(t, relayAddress))
	if err != nil {
		t.Fatal(err)
	}
	leave(t, folder, "relay", relay)
	take(t, folder, "path", time.Minute)
}

// runNAT is a router: rule is how it gives a port to what goes out. It passes the open port in to the hub.
func runNAT(t *testing.T, folder string, side site, rule string) {
	take(t, folder, "wired-nat-"+side.name, 10*time.Second)
	forwardPackets(t)
	system(t, "ip address add "+side.outside+" peer "+relayAddress+" dev inner")
	system(t, "ip link set inner up")
	system(t, "ip route add default via "+relayAddress)
	system(t, "nft add table ip nat")
	system(t, "nft add chain ip nat out { type nat hook postrouting priority 100 ; }")
	system(t, "nft add rule ip nat out oifname inner "+rule)
	if side == hubSite {
		system(t, "nft add chain ip nat in { type nat hook prerouting priority -100 ; }")
		system(t, fmt.Sprintf("nft add rule ip nat in iifname inner udp dport %d dnat to %s", openPort, side.inside))
	}
	// A router drops what no computer behind it asked for.
	system(t, "nft add table ip filter")
	system(t, "nft add chain ip filter through { type filter hook forward priority 0 ; policy drop ; }")
	system(t, "nft add rule ip filter through iifname != inner accept")
	system(t, "nft add rule ip filter through ct state established,related accept")
	system(t, "nft add rule ip filter through ct status dnat accept")
	// It takes none for itself either: a packet that it took would hold the port that the computer behind it needs.
	system(t, "nft add chain ip filter own { type filter hook input priority 0 ; policy drop ; }")
	system(t, "nft add rule ip filter own iifname != inner accept")
	system(t, "nft add rule ip filter own ct state established,related accept")
	startBehind(t, folder, side.name, cable{side.name + "0", side.gateway + "/24"})
	take(t, folder, "path", time.Minute)
}

func runHubPart(t *testing.T, folder string) {
	joinSite(t, folder, hubSite)
	cfg := tunnel.HubConfig{
		Key:          tunnel.NewPrivateKey(),
		PresharedKey: tunnel.NewPresharedKey(),
		Relay:        relayOfNetwork(t, folder),
		Admit:        func(tunnel.DeviceKey) bool { return true },
	}
	if _, err := fmt.Sscan(os.Getenv(natPortEnv), &cfg.UDPPort); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(t.Context(), 20*time.Second)
	defer cancel()
	hub, err := tunnel.StartHub(ctx, cfg)
	if err != nil {
		t.Fatalf("StartHub: %v", err)
	}
	defer hub.Close()
	leave(t, folder, "hub", []byte(hub.Address().Reveal()))
	take(t, folder, "path", time.Minute)
}

func runDevicePart(t *testing.T, folder string) {
	joinSite(t, folder, deviceSite)
	address, err := tunnel.ParseAddress(string(take(t, folder, "hub", 30*time.Second)))
	if err != nil {
		t.Fatal(err)
	}
	device, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: tunnel.NewPrivateKey(), Hub: address})
	if err != nil {
		t.Fatal(err)
	}
	defer device.Close()
	ctx, cancel := context.WithTimeout(t.Context(), 20*time.Second)
	defer cancel()
	if err := device.Register(ctx); err != nil {
		t.Fatalf("the device does not reach the hub: %v", err)
	}
	got := tunnel.PathNone
	for end := time.Now().Add(6 * time.Second); got != tunnel.PathDirect && time.Now().Before(end); time.Sleep(500 * time.Millisecond) {
		ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
		path, err := device.Path(ctx)
		cancel()
		if err == nil {
			got = path.Kind
		}
	}
	leave(t, folder, "path", []byte(got))
}

// cable is the end of a network cable that stays with the part that made it.
type cable struct{ name, address string }

// startBehind starts a part of the network and gives it the other end of a new cable, with the name "inner".
func startBehind(t *testing.T, folder, part string, outer cable) {
	t.Helper()
	command := natPart(t.Context(), part, folder, 0)
	command.Stdout, command.Stderr = os.Stdout, os.Stderr
	if err := command.Start(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = command.Wait() })
	system(t, fmt.Sprintf("ip link add %s type veth peer name inner netns %d", outer.name, command.Process.Pid))
	system(t, "ip address add "+outer.address+" dev "+outer.name)
	system(t, "ip link set "+outer.name+" up")
	leave(t, folder, "wired-"+part, nil)
}

// joinSite gives the computer behind a NAT its address.
func joinSite(t *testing.T, folder string, side site) {
	t.Helper()
	take(t, folder, "wired-"+side.name, 20*time.Second)
	system(t, "ip link set lo up")
	system(t, "ip address add "+side.inside+"/24 dev inner")
	system(t, "ip link set inner up")
	system(t, "ip route add default via "+side.gateway)
}

func forwardPackets(t *testing.T) {
	t.Helper()
	if err := os.WriteFile("/proc/sys/net/ipv4/ip_forward", []byte("1"), 0); err != nil {
		t.Fatal(err)
	}
}

func relayOfNetwork(t *testing.T, folder string) tunnel.Relay {
	t.Helper()
	var relay tunnel.Relay
	if err := json.Unmarshal(take(t, folder, "relay", 20*time.Second), &relay); err != nil {
		t.Fatal(err)
	}
	return relay
}

func system(t *testing.T, line string) {
	t.Helper()
	words := strings.Fields(line)
	if output, err := exec.CommandContext(t.Context(), words[0], words[1:]...).CombinedOutput(); err != nil {
		t.Fatalf("%s: %v: %s", line, err, output)
	}
}

// leave gives the other parts of the network a file; take waits for it.
func leave(t *testing.T, folder, name string, content []byte) {
	t.Helper()
	draft := filepath.Join(folder, "."+name)
	if err := os.WriteFile(draft, content, 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.Rename(draft, filepath.Join(folder, name)); err != nil {
		t.Fatal(err)
	}
}

func take(t *testing.T, folder, name string, limit time.Duration) []byte {
	t.Helper()
	for end := time.Now().Add(limit); time.Now().Before(end); time.Sleep(50 * time.Millisecond) {
		file, err := os.Open(filepath.Join(folder, name))
		if errors.Is(err, fs.ErrNotExist) {
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		defer file.Close()
		content, err := io.ReadAll(file)
		if err != nil {
			t.Fatal(err)
		}
		return content
	}
	t.Fatalf("no %s in %s", name, limit)
	return nil
}
