// Answers of the harness in place of the hub, for what the hub asks of a live device: the fleet has no machine behind its devices.
import type { BrowserContext, Route } from "../engine.ts";
import { operationOf } from "../traffic.ts";

type Fields = Record<string, unknown>;

/** The `data` of an operation, from its variables; `real` asks the hub. */
export type Answers = Record<string, (variables: Fields, real: () => Promise<Fields>) => Fields | Promise<Fields>>;

async function answer(route: Route, answers: Answers): Promise<void> {
  const sent = route.request().postData();
  const own = answers[operationOf(sent) ?? ""];
  if (own === undefined || sent === null) return route.fallback();
  const { variables = {} } = JSON.parse(sent) as { variables?: Fields };
  const real = async (): Promise<Fields> => (JSON.parse(await (await route.fetch()).text()) as { data: Fields }).data;
  return route.fulfill({ contentType: "application/json", body: JSON.stringify({ data: await own(variables, real) }) });
}

/** Every request to the hub then passes through the harness, which costs each of them some milliseconds. */
export async function standIn(context: BrowserContext, answers: Answers): Promise<void> {
  await context.route("**/graphql", (route) => answer(route, answers));
}
