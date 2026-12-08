#!/usr/bin/perl
use strict;
use warnings;
use JSON::PP qw(decode_json encode_json);
$| = 1;
if (($ARGV[0] // '') eq '--version') {
    print "codex-cli 0.174.0
";
    exit 0;
}
if (($ARGV[0] // '') eq 'sandbox') {
    my $where;
    while (@ARGV && $ARGV[0] ne '--') {
        my $arg = shift @ARGV;
        $where = shift @ARGV if $arg eq '-C';
    }
    shift @ARGV;
    my $git = shift @ARGV // '';
    die 'fixture expects a scoped Git read' if !defined($where) || $git !~ m{(?:^|/)git$};
    chdir($where) or die $!;
    exec {$git} $git, @ARGV;
    die $!;
}
my $parent = '0190b000-0000-7000-8000-000000000001';
my $child = '0190b000-0000-7000-8000-000000000002';
my $model = 'fixture-model';
my $session = $parent;
my $count = 0;

sub say_json { print encode_json($_[0]), "\n"; }
sub reply { say_json({id => $_[0], result => $_[1]}); }
sub note { say_json({method => $_[0], params => $_[1]}); }

while (my $line = <STDIN>) {
    my $request = decode_json($line);
    my $method = $request->{method} // '';
    my $params = $request->{params} // {};
    my $id = $request->{id};
    open my $seen, '>>', 'side-chat-wire.jsonl' or die $!;
    print $seen $line;
    close $seen or die $!;
    next unless defined $id;
    if ($method eq 'initialize') {
        my $version = -f 'older-initialize' ? '0.170.0' : '0.174.0';
        reply($id, {userAgent => "Codex Desktop/$version (synthetic fixture)"});
    } elsif ($method eq 'thread/start') {
        reply($id, {thread => {id => $parent}, model => $model, modelProvider => 'fixture'});
        note('thread/started', {thread => {id => $parent}});
    } elsif ($method eq 'turn/start') {
        my $turn = $session eq $parent ? 'parent-turn-' . ++$count : 'child-turn-1';
        if (($params->{input}[0]{text} // '') eq 'reject the delegated brief') {
            reply($id + 500, {turn => {id => 'unrelated-turn'}});
            say_json({id => $id, error => {code => -32602, message => 'fixture denied input'}});
            next;
        }
        reply($id, {turn => {id => $turn}});
        note('turn/started', {threadId => $session, turn => {id => $turn, status => 'inProgress'}});
        if (($params->{input}[0]{text} // '') eq 'hold the report turn') {
            for (1..300) {
                last if -f 'settle-report-turn';
                select undef, undef, undef, 0.02;
            }
        }
        if (-f 'usage-fixture') {
            my $for = -f 'wrong-usage-session' ? 'different-provider-session' : $session;
            my $input = $session eq $parent ? $count * 100 : 9000;
            note('thread/tokenUsage/updated', {threadId => $for, turnId => $turn,
                tokenUsage => {total => {inputTokens => $input, outputTokens => 12}}});
        }
        note('turn/completed', {threadId => $session, turn => {id => $turn, status => 'completed'}});
    } elsif ($method eq 'config/read') {
        my $config = -f 'enabled-mcp'
            ? {mcp_servers => {fixture => {command => '/bin/false', enabled => JSON::PP::true}}}
            : {};
        reply($id, {config => $config, origins => {}});
    } elsif ($method eq 'thread/fork') {
        $session = $child;
        my $turns = [{id => 'parent-turn-1', status => 'completed'}];
        push @$turns, {id => 'parent-turn-2', status => 'completed'} if -f 'shifted-fork';
        reply($id, {
            thread => {id => $child, forkedFromId => $parent, turns => $turns},
            model => $model, modelProvider => 'fixture', approvalPolicy => 'never', cwd => $params->{cwd},
            sandbox => {type => 'readOnly', networkAccess => (-f 'widened-fork' ? JSON::PP::true : JSON::PP::false)},
        });
    } elsif ($method eq 'thread/goal/get') {
        select(undef, undef, undef, 0.01) until -f 'release-goal';
        my $goal = -f 'active-goal' ? {status => 'active'} : undef;
        if (-f 'early-turn') {
            print encode_json({method => 'turn/started', params => {threadId => $session, turn => {id => 'unsolicited', status => 'inProgress'}}})
                . "\n" . encode_json({id => $id, result => {goal => $goal}}) . "\n";
        } else {
            reply($id, {goal => $goal});
        }
    } else {
        reply($id, {});
    }
}
