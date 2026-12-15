# Internet exits

Use **Extensions → Internet exit** on a Mac or Linux desktop. On the client, copy the device key shown under **Use another node**. This client must have joined a hub. On the exit, choose **Share this connection**, enter that public key and create a code. Send the code privately to the client. Paste it and choose **Start proxy**. Only the selected key can connect. Sharing ends when the offer process stops. A new offer creates a new code.

Set the application proxy to SOCKS5 at `127.0.0.1:1080` and enable remote DNS. A quick check is `curl --proxy socks5h://127.0.0.1:1080 https://api.vultr.com/v2/regions`. Stop sharing and repeat the request. It should fail. Local programs that can reach this loopback socket can use it while it runs. The proxy uses Cloudflare DNS over TCP through the exit for host names. Both ends restrict destinations to public addresses.

## Linux nodes

Any Linux node with the Link program can offer an exit. Run `anima-link exit offer`, paste the allowed public key, press Return and keep the process running. For an operator relay, use `anima-link exit -relay relay.example.org offer`. The default uses Tailcat's relay selection. The normal device service can keep running. For a command-line client use `anima-link exit -state DIR connect` with the enrolled device directory and paste the code on stdin.

## Renting a node

Open **Vultr** under Internet exit. Choose **Find locations**, a country and city, and a plan. Check the price in Vultr. Supply a unique order name, a Vultr API key and the ID of an SSH key already in the account. The purchase creates a Debian 13 x64 VM with IPv6. **Check order** looks up that name on the same computer. If a reply is lost, reuse the order name. A second submission with that name checks the original order. The local order contains the SSH key ID and a random instance tag. The API token is used for one request sequence.

When the VM is active, verify its SSH host key against the Vultr console and establish a trusted SSH connection. From the checkout, run the following with the VM's address. The second argument is the Linux amd64 Link binary from `link/build.sh`.

```sh
deploy/exits/offer root@HOST link/bin/anima-link-linux-amd64
```

Paste the client public key and press Return. Keep SSH open while using the code. Closing the session stops sharing. The VM continues to incur charges until deletion. Enter the order name and API key, check the order, confirm the displayed instance ID and delete. Check the provider for completion.

## Optional device routing

The experimental `tun.json` profile uses sing-box 1.14.9 as the OS routing adapter. It requests IPv4 and IPv6 routes, sends DNS through the proxy and exempts the Link transport by process name to avoid a loop. This requires process detection and permission to manage a virtual interface. The profile has passed configuration validation. The real-device test is still open.

On a test device with local console access, start the Anima proxy first. Run `sing-box check -c deploy/exits/tun.json`, then `sudo sing-box run -c deploy/exits/tun.json`. Compare public addresses and DNS with the exit and test the hub connection. Stop sing-box with Ctrl+C before stopping the proxy. Check that the original routes return.
