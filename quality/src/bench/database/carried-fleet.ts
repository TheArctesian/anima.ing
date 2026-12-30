// The sub-command `carried-fleet`: a cluster made by `anima-database serve`, migrated by the hub and filled with the small fleet.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { fillWith, fleetShape, shapeVariables, volumes } from "../fleet.ts";
import { hubEnvironment } from "../hub/session.ts";
import { BenchError } from "../hub/runs.ts";
import { CLUSTER_DIR } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { RUNS_DIR } from "../run-record.ts";
import { carriedContext, FLEET_ROOT, onPlace, placeAt, serve, signedIn, terminate } from "./place.ts";

export const carriedFleet: Command = async (root, args) => {
  const context = carriedContext(root, args);
  if (existsSync(FLEET_ROOT)) throw new BenchError(`${FLEET_ROOT} is there already; delete it to make it again`);
  mkdirSync(CLUSTER_DIR, { recursive: true });
  let made = false;
  const removeHalfMade = (): void => {
    if (!made) rmSync(FLEET_ROOT, { recursive: true, force: true });
  };
  return onPlace(placeAt(context, FLEET_ROOT), async (place) => {
    const serving = await serve(place);
    const owner = signedIn(place, "owner");
    const migrated = Bun.spawnSync([releaseBinary(context.tree, "anima-hub"), "migrate"], {
      env: hubEnvironment(place.socketDir, join(place.root, "urls", "owner.url"), { tree: context.tree, fleet: "" }, 18999), stdout: "ignore", stderr: "inherit",
    });
    if (migrated.exitCode !== 0) throw new BenchError(`anima-hub migrate ended with ${migrated.exitCode}`);
    const shape = { ...fleetShape("small", 1), name: owner.database };
    fillWith(owner, shape, "fleet.sql", shapeVariables(shape));
    const out = join(RUNS_DIR, "fleet-volumes-carried.json");
    writeFileSync(out, JSON.stringify({ fleet: shape, commit: context.commit, tables: volumes(owner, owner.database) }, null, 2) + "\n");
    await terminate(serving, false);
    made = true;
    console.log(`bench: ${FLEET_ROOT} made; volumes in ${out}`);
  }).finally(removeHalfMade);
};
