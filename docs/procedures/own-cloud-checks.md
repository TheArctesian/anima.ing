# The checks of the own cloud accounts in one sitting

Version: 1. Date: 2026-12-31. This procedure gives the order in which to do HT-517, HT-518, HT-519, HT-531,
HT-NEW-severalservers and HT-NEW-shortconnection of [need-human-testing.md](../need-human-testing.md) with the fewest servers. The
entries hold the full steps and the expected results. This page adds no requirement.

**Time:** about 2 hours. One hour of it is a wait. **Cost:** about 0.10 euro at Hetzner Cloud and less than 0.50 dollar at Amazon Web
Services, Azure and Google Cloud together, with the smallest sizes. This is an estimate: look at the price that "New server" shows.
Each provider bills a started hour, so delete a server when its step says so.

**Before:** a hub with these functions and a link, a separate test project at each provider, and a text file for the results.

## Part 1: Hetzner Cloud (about 80 minutes, 4 servers)

1. Make a project "anima-test" and an API token with Read & Write.
2. Paste a wrong token, then the correct one (HT-517 steps 1 and 2; HT-NEW-shortconnection steps 1, 2 and 8).
3. Set the month limit to 1 euro and try to make the smallest server (HT-518 step 1). Then remove the limit.
4. Order 2 servers `test` of the smallest size with "After 1 hour" (HT-NEW-severalservers steps 1 to 3; HT-517 steps 3 to 5). Write down the time.
   They go by themselves one hour later: that is HT-518 step 2.
5. While they start, plan 2 more with a low limit, and use the command with the answer no (HT-NEW-severalservers steps 4 and 5).
6. In the Hetzner Console, make the server `Test Box 1` with Ubuntu, and import it (HT-519 steps 1 to 7).
7. With an API key for cloud servers, ask a coding agent for one server, for a server past the limit and for a delete
   (HT-517 step 8, HT-518 step 6). Set "When idle for 1 hour" on that server and leave it alone (HT-518 step 3).
8. Delete the token in the console and open "New server". Then paste a new token (HT-517 step 9).
9. After one hour, look that the two servers of step 4 are gone at Hetzner and in Devices. After a little more, the server of step 7 is gone.

## Part 2: Amazon Web Services, Azure and Google Cloud (about 40 minutes, 3 servers)

Do this during the wait of part 1.

1. For each of the three, run the command that the form gives and paste the result (HT-NEW-shortconnection steps 5 and 6).
2. Compare two prices with the page of the provider (HT-518 step 4, HT-531 steps 2 and 7).
3. Make one server of the smallest size with at least 1 GB of memory, look that it is in Devices, and delete it at once (HT-531 steps 3, 4 and 7).
4. Delete the keys at the provider (HT-531 step 10).

## Part 3: what can wait

These steps need a restart of the hub, a second user or a wait of 30 minutes: HT-517 step 10, HT-519 step 8, HT-531 steps 5 and 9.

## At the end

1. In Devices, "Add device", "Server in your own cloud", look that the list has no server of the test.
2. At each provider, look that no server, disk or address is there. For Azure, look that no resource group of the test is there.
3. Tell a session the result of each entry. It writes Passed or Failed with the date.
