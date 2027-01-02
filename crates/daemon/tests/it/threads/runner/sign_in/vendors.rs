//! Made programs of the vendors: no page and no account of a vendor is real here.

use std::time::Duration;

use super::super::Kit;

pub(super) const PAGE: &str = "https://github.com/login/oauth/authorize?client_id=Ov23ctDVkRmgkPke0Mmm&redirect_uri=http%3A%2F%2F127.0.0.1%3A50123%2Fcallback&scope=repo&state=made&code_challenge=made&code_challenge_method=S256";

/// Signs in when `approved` is there, and is refused when `denied` is there.
pub(super) const COPILOT: &str = r#"#!/usr/bin/perl
$| = 1;
if ($ARGV[0] eq '--version') { print "GitHub Copilot CLI 1.0.129.\n"; exit; }
if ($ARGV[0] eq 'login') {
    open(my $file, '>', 'HOME/login-started'); print $file "$$ $ENV{GITHUB_TOKEN}$ENV{GH_TOKEN} $ENV{BROWSER}"; close($file);
    print "visit:\nPAGE\n\nWaiting for authorization...\n";
    while (1) {
        if (-e 'HOME/denied') { print STDERR "The user has denied your application access.\n"; exit 1; }
        if (-e 'HOME/approved') { open(my $login, '>', 'HOME/login'); close($login); exit 0; }
        select(undef, undef, undef, 0.02);
    }
}
my $agent = 'https://agentclientprotocol.com/protocol/session-modes#agent';
while (my $line = <STDIN>) {
    if ($line =~ /"method":"initialize"/) {
        print qq({"jsonrpc":"2.0","id":"copilot-initialize","result":{"protocolVersion":1}}\n);
    } elsif ($line =~ /"method":"session\/new"/) {
        print -e 'HOME/login'
            ? qq({"jsonrpc":"2.0","id":"copilot-session","result":{"sessionId":"made","models":{"availableModels":[{"modelId":"auto","name":"Auto"}],"currentModelId":"auto"}}}\n)
            : qq({"jsonrpc":"2.0","id":"copilot-session","error":{"code":-32000,"message":"Authentication required"}}\n);
    } elsif ($line =~ /"configId":"allow_all"/ && $line =~ /"value":"(\w+)"/) {
        print qq({"jsonrpc":"2.0","id":"copilot-mode","result":{"configOptions":[{"id":"mode","currentValue":"$agent"},{"id":"allow_all","currentValue":"$1"}]}}\n);
    } elsif ($line =~ /"method":"session\/prompt"/) {
        open(my $file, '>', 'HOME/prompted'); print $file $line; close($file);
    }
}
"#;

/// The local server of `OpenCode`: it answers only calls with its password.
pub(super) const OPENCODE: &str = r#"#!/usr/bin/perl
use IO::Socket::INET;
$| = 1;
if ($ARGV[0] eq '--version') { print "opencode v2.7.0\n"; exit; }
if ($ARGV[0] eq 'serve') {
    my $server = IO::Socket::INET->new(LocalAddr => '127.0.0.1', LocalPort => 0, Listen => 5) or die;
    open(my $file, '>', 'HOME/login-started'); print $file "$$ " . length($ENV{OPENCODE_SERVER_PASSWORD}); close($file);
    print "server listening on http://127.0.0.1:" . $server->sockport . "\n";
    while (my $client = $server->accept) {
        my ($head, $length, $known) = (scalar <$client>, 0, 0);
        while (my $line = <$client>) {
            last if $line =~ /^\r?\n$/;
            $length = $1 if $line =~ /^content-length: (\d+)/i;
            $known = 1 if $line =~ /^authorization: Basic \S{80,}/i;
        }
        my $body = '';
        read($client, $body, $length) if $length;
        my $answer = '{"data":{"id":"github-copilot"}}';
        if ($head =~ m{^POST /api/integration/github-copilot/connect/oauth } && $body =~ /"deploymentType":"github.com"/) {
            $answer = '{"data":{"attemptID":"att_1","url":"https://github.com/login/device","instructions":"Enter code: WDJB-MJHT","mode":"auto"}}';
        } elsif ($head =~ m{^GET /api/integration/github-copilot/connect/oauth/att_1 }) {
            my $status = -e 'HOME/denied' ? '"failed","message":"Device authorization failed: access_denied"' : -e 'HOME/approved' ? '"complete"' : '"pending"';
            if (-e 'HOME/approved') { open(my $login, '>', 'HOME/login'); close($login); }
            $answer = qq({"data":{"status":$status}});
        }
        if ($head =~ m{^POST /api/integration/anthropic/connect/key } && $known) {
            open(my $kept, '>', 'HOME/kept'); print $kept $body; close($kept);
            open(my $login, '>', 'HOME/login'); close($login);
        }
        my $code = $known ? '200 OK' : '401 Unauthorized';
        print $client "HTTP/1.1 $code\r\ncontent-type: application/json\r\ncontent-length: " . length($answer) . "\r\nconnection: close\r\n\r\n$answer";
        close($client);
    }
}
while (my $line = <STDIN>) {
    if ($line =~ /"method":"initialize"/) {
        print qq({"jsonrpc":"2.0","id":"opencode-initialize","result":{"protocolVersion":1,"agentInfo":{"version":"2.7.0"}}}\n);
    } elsif ($line =~ /"method":"session\/new"/) {
        my $options = '"configOptions":[{"id":"model","currentValue":"a/b","options":[{"value":"a/b","name":"B"}]},{"id":"mode","currentValue":"build"}]';
        print -e 'HOME/login'
            ? qq({"jsonrpc":"2.0","id":"opencode-session","result":{"sessionId":"made",$options}}\n)
            : qq({"jsonrpc":"2.0","id":"opencode-session","error":{"code":-32603,"message":"Internal error","data":{"errorName":"CatalogNotReady"}}}\n);
    }
}
"#;

pub(super) async fn written(kit: &Kit, name: &str) -> String {
    for _ in 0..400 {
        if let Ok(text) = std::fs::read_to_string(kit.path(name))
            && !text.is_empty()
        {
            return text;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{name} was not written");
}

/// Whether the process that wrote `login-started` is gone.
pub(super) async fn program_ended(kit: &Kit) {
    let started = written(kit, "login-started").await;
    let id: i32 = started.split(' ').next().unwrap().parse().unwrap();
    let id = rustix::process::Pid::from_raw(id).unwrap();
    for _ in 0..400 {
        if rustix::process::test_kill_process(id).is_err() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the program of the sign-in still runs");
}
