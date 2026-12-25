// K87: what the bubbles add when the detailed status is on: the code file, tests, changed lines, progress and time.
// The counts come from Rust (agents/mcp/hook_details.rs), which lets no path and nothing of a command but its name through. No DOM here.

export interface AgentDetails {
  /** The code file it reads or edits; only its name. */
  file?: string;
  work?: 'test' | 'build';
  /** The command's name from a fixed list (`git commit`). */
  command?: string;
  /** An edit that was made; `key` tells files apart. */
  edit?: { key: string; added: number; removed: number };
  /** A test command ended. Empty: its output does not say how many passed. */
  tests?: { runner: string; passed: number; failed: number }[];
  /** The whole to-do list: done, total. */
  todos?: [number, number];
  /** One task of the list: its id and new status. */
  task?: [string, string];
  /** The name of that task, or of the one in progress in the whole list. */
  taskTitle?: string;
}

interface Report {
  kind: string;
  status?: string;
  hook?: string;
  tool?: string;
  details?: AgentDetails;
}

/** What an agent did since the user's last prompt. */
export interface Turn {
  startedAt: number;
  /** When it reported done; the next report after that begins a new turn. */
  endedAt: number | null;
  files: Set<string>;
  added: number;
  removed: number;
  /** Each runner's last run, so running the tests again replaces the old result. */
  tests: Map<string, [number, number]>;
  tasks: Map<string, { status: string; title?: string }>;
  todos: [number, number] | null;
  /** The task in progress, from `todos`. */
  todoTitle?: string;
}

/** The texts that only say what kind of work goes on; the icon says it too, so the task's or file's name takes their place. */
const GENERIC = new Set([
  'Writing code…', 'Reading code…', 'Running a command…', 'Searching the project…', 'Looking things up…', 'Using a tool…', 'Using a skill…',
  'Using an MCP tool…', 'Updating the to-do list…', 'Working on it…', 'Continuing…', 'Thinking…', 'Planning the code…', 'Wrapping up…',
]);
const PROMPT_HOOKS = new Set(['userpromptsubmit', 'beforesubmitprompt', 'pre_user_prompt', 'beforeagent']);
/** Tool reports that race behind the turn's end still belong to it (as in AgentCompanionController.handleEvent). */
const LATE_MS = 1500;
const MAX_TURNS = 64;

function newTurn(now: number, before?: Turn): Turn {
  const turn: Turn = { startedAt: now, endedAt: null, files: new Set(), added: 0, removed: 0, tests: new Map(), tasks: new Map(), todos: null };
  // A list that is not finished goes on in the next turn.
  if (before) {
    const [done, total] = progress(before);
    if (done < total) {
      turn.tasks = before.tasks;
      turn.todos = before.todos;
      turn.todoTitle = before.todoTitle;
    }
  }
  return turn;
}

function progress(turn: Turn): [number, number] {
  if (turn.todos) return turn.todos;
  return [[...turn.tasks.values()].filter((t) => t.status === 'completed').length, turn.tasks.size];
}

function currentTask(turn: Turn): string | undefined {
  if (turn.todos) return turn.todoTitle;
  return [...turn.tasks.values()].filter((t) => t.status === 'in_progress').pop()?.title;
}

export class TurnReports {
  private readonly turns = new Map<string, Turn>();

  get(session: string): Turn | undefined {
    return this.turns.get(session);
  }

  /** While the option is off nothing is kept, so turning it on cannot show an old turn's time. */
  clear(): void {
    this.turns.clear();
  }

  record(session: string, ev: Report, now: number): void {
    const hook = ev.hook?.toLowerCase() ?? '';
    if (hook === 'sessionend' || hook === 'session_end') {
      this.turns.delete(session);
      return;
    }
    if (ev.kind !== 'status' || ev.status === 'idle') return;
    let turn = this.turns.get(session);
    const ended = turn?.endedAt != null && ev.status !== 'done' && !(ev.tool && now - turn.endedAt < LATE_MS);
    if (!turn || ended || PROMPT_HOOKS.has(hook)) {
      turn = newTurn(now, turn);
      this.turns.delete(session);
      this.turns.set(session, turn);
      if (this.turns.size > MAX_TURNS) this.turns.delete(this.turns.keys().next().value as string);
    }
    if (ev.status === 'done') turn.endedAt = now;
    if (ev.details) add(turn, ev.details);
  }
}

function add(turn: Turn, d: AgentDetails): void {
  if (d.edit) {
    turn.files.add(d.edit.key);
    turn.added += d.edit.added;
    turn.removed += d.edit.removed;
  }
  if (d.tests) {
    // A run that cannot be read: the older counts may no longer be true.
    if (d.tests.length === 0) turn.tests.clear();
    for (const t of d.tests) turn.tests.set(t.runner, [t.passed, t.failed]);
  }
  if (d.todos) {
    turn.todos = d.todos;
    turn.todoTitle = d.taskTitle;
  }
  if (d.task) {
    const [id, status] = d.task;
    turn.todos = null;
    const title = d.taskTitle ?? turn.tasks.get(id)?.title;
    // Taken out first, so the one started last is the last in the map.
    turn.tasks.delete(id);
    if (status !== 'deleted') turn.tasks.set(id, { status, title });
  }
}

/** `128 ✓` or `126 ✓ 2 ✗`; empty when nothing ran. */
function testText(counts: Iterable<[number, number]>): string {
  let passed = 0;
  let failed = 0;
  for (const [p, f] of counts) {
    passed += p;
    failed += f;
  }
  if (passed + failed === 0) return '';
  return failed > 0 ? `${passed} ✓ ${failed} ✗` : `${passed} ✓`;
}

/** Whole minutes; nothing under one. */
export function elapsedText(ms: number): string {
  const min = Math.floor(ms / 60_000);
  if (min < 1) return '';
  return min < 60 ? `${min}m` : `${Math.floor(min / 60)}h ${String(min % 60).padStart(2, '0')}m`;
}

/**
 * A bubble's line with the details. `text` is as it was reported; `iconText` is the one that names the icon.
 * The generic text gives way to the test result, the task's name, the file or the command's name, in that order, so the line stays one glance long.
 */
export function detailLine(
  text: string,
  status: string,
  details: AgentDetails | undefined,
  turn: Turn | undefined,
  now: number,
  translate: (text: string) => string,
): { iconText: string; text: string } {
  let iconText = text;
  if (text === 'Running a command…') {
    if (details?.work === 'test') iconText = 'Running tests…';
    else if (details?.work === 'build') iconText = 'Building…';
  }
  let main = translate(iconText);
  const result = testText((details?.tests ?? []).map((t): [number, number] => [t.passed, t.failed]));
  const busy = status === 'working' || status === 'thinking';
  if (result && status === 'error' && text === 'A tool failed') main = `🧪 ${result}`;
  else if (result && status === 'working') main = result;
  else if (busy && GENERIC.has(text)) {
    const command = details?.command && translate('Running {name}…').replace('{name}', details.command);
    main = (turn && currentTask(turn)) ?? details?.file ?? command ?? main;
  }

  const parts = [main];
  if (turn && status === 'done') {
    // Some clients say which file they edited, not how much.
    const lines = turn.added + turn.removed > 0 ? ` +${turn.added} −${turn.removed}` : '';
    if (turn.files.size > 0) parts.push(`📄 ${turn.files.size}${lines}`);
    const tests = testText(turn.tests.values());
    if (tests) parts.push(`🧪 ${tests}`);
    parts.push(elapsedText(now - turn.startedAt));
  } else if (turn && busy) {
    const [done, total] = progress(turn);
    if (total > 0) parts.push(`${done}/${total}`);
    parts.push(elapsedText(now - turn.startedAt));
  }
  return { iconText, text: parts.filter(Boolean).join(' · ') };
}
