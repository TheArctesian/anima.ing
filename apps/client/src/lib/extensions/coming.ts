/** The hub sends no description; each sentence is from extensions-plan.md Section 4, with no date or promise beyond it (R-223). */
const WILL_DO: Readonly<Record<string, string>> = {
  map: 'It will show where you were, the places that you use, and where your sites and belongings are.',
  writing: 'It will keep your notes, drafts and documents in Anima.ing.',
  secrets: 'It will keep global secrets and project secrets on the hub, and give them to a command or to the model gateway.',
  people: 'It will be a directory of the people that you know, each with their accounts and your history of contact.',
  money: 'It will show balances, transactions, investments, recurring costs and net worth across your accounts. It will never move money.',
  history: 'It will show what happened, from all sources, on one timeline.',
  health: 'It will keep health and fitness data from your devices and reports in one place. It will not diagnose.',
  documents: 'It will keep copies of your important documents and their expiry dates.',
  reminders: 'It will be the page of your reminders: the list and the editor of the rules.',
  wardrobe: 'It will keep a record of each item of clothing, with a photo and its place.',
  model_gateway: 'It will give each of your computers one address for AI model requests. The keys stay on the hub.',
};

/** What a built extension does, so its row has a line as the others do (extensions-plan.md Section 4.2). */
const DOES: Readonly<Record<string, string>> = {
  projects: 'A page of your projects, with their repositories, deployments and builds.',
  code: 'Run coding agents side by side. Running sessions continue when it is off.',
  voice: 'Experimental. Hold a key and speak to your Mac. Set it up in Settings on each Mac.',
  library: 'Scan books, compare editions and keep track of your shelves and reading notes.',
};

export function does(key: string): string {
  return DOES[key] ?? '';
}

export function willDo(key: string): string {
  return WILL_DO[key] ?? '';
}
