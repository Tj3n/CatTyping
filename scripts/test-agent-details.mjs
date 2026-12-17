import assert from 'node:assert/strict';
import test from 'node:test';
import { detailLine, elapsedText, TurnReports } from '../src/agents/agentDetails.ts';
import { agentIcon, agentTextKey } from '../src/agents/agentText.ts';

const MIN = 60_000;
const same = (s) => s;
const prompt = { kind: 'status', status: 'working', hook: 'UserPromptSubmit' };
const post = (details) => ({ kind: 'status', status: 'working', hook: 'PostToolUse', tool: 'x', details });
const done = { kind: 'status', status: 'done', hook: 'Stop' };

/** Plays events (`[minute, event]`) and returns the turn's line for a status at a minute. */
function play(events) {
  const reports = new TurnReports();
  for (const [at, ev] of events) reports.record('s', ev, at * MIN);
  return (text, status, at, details) => detailLine(text, status, details, reports.get('s'), at * MIN, same).text;
}

test('K87: the result is one short line with files, lines, tests and time', () => {
  const line = play([
    [0, prompt],
    [1, post({ file: 'a.ts', edit: { key: '1', added: 40, removed: 5 } })],
    [2, post({ file: 'a.ts', edit: { key: '1', added: 1, removed: 1 } })],
    [3, post({ edit: { key: '2', added: 1, removed: 1 } })],
    [4, post({ work: 'test', tests: [{ runner: 'node', passed: 120, failed: 8 }] })],
    [5, post({ work: 'test', tests: [{ runner: 'node', passed: 126, failed: 2 }] })],
    [6, post({ work: 'test', tests: [{ runner: 'cargo', passed: 4, failed: 0 }] })],
    [12, done],
  ]);
  assert.equal(line('Done!', 'done', 12), 'Done! · 📄 2 +42 −7 · 🧪 130 ✓ 2 ✗ · 12m');
});

test('K87: with nothing to add the text is as without the option', () => {
  const line = play([[0, prompt], [0.5, done]]);
  assert.equal(line('Done!', 'done', 0.5), 'Done!');
  assert.equal(line('Waiting for your OK', 'waiting', 9, { file: 'a.ts', work: 'test' }), 'Waiting for your OK');
  assert.equal(detailLine('3/8 · Fix login', 'working', undefined, undefined, 0, same).text, '3/8 · Fix login');
});

test('K87: working shows the file or the kind of command, progress and minutes', () => {
  const line = play([[0, prompt], [0, post({ task: ['1', 'pending'] })], [0, post({ task: ['2', 'pending'] })], [1, post({ task: ['1', 'completed'] })]]);
  assert.equal(line('Writing code…', 'working', 3, { file: 'a.ts' }), 'a.ts · 1/2 · 3m');
  assert.equal(line('Running a command…', 'working', 3, { work: 'test' }), 'Running tests… · 1/2 · 3m');
  assert.equal(line('Running a command…', 'working', 0, { work: 'test', tests: [{ runner: 'js', passed: 5, failed: 0 }] }), '5 ✓ · 1/2');
  assert.equal(line('A tool failed', 'error', 3, { work: 'test', tests: [{ runner: 'js', passed: 5, failed: 1 }] }), '🧪 5 ✓ 1 ✗');
  assert.equal(line('Running a command…', 'working', 3, { command: 'git commit' }), 'Running git commit… · 1/2 · 3m');
  assert.equal(line('Running a command…', 'working', 3, { work: 'test', command: 'cargo test' }), 'Running cargo test… · 1/2 · 3m');
  assert.equal(line('A tool failed', 'error', 3, undefined), 'A tool failed');
  const icon = (details) => agentIcon(detailLine('Running a command…', 'working', details, undefined, 0, same).iconText, 'working');
  assert.deepEqual([icon({ work: 'test' }), icon({ work: 'build' }), icon(undefined)], ['🧪', '🔨', '💻']);
});

test('K95: the command stands where the language puts it', () => {
  const ja = (s) => (s === 'Running {name}…' ? '{name} を実行中…' : s);
  assert.equal(detailLine('Running a command…', 'working', { command: 'git commit' }, undefined, 0, ja).text, 'git commit を実行中…');
  assert.equal(agentTextKey('Running {name}…'), 'running_name');
});

test('K87: the name of the task in progress takes the place of the file and the generic text', () => {
  const task = (id, status, taskTitle) => post({ task: [id, status], taskTitle });
  const start = [[0, prompt], [0, task('1', 'pending', 'Read the code')], [0, task('2', 'pending', 'Write the test')], [0, task('2', 'in_progress')]];
  const line = play(start);
  assert.equal(line('Writing code…', 'working', 3, { file: 'a.ts' }), 'Write the test · 0/2 · 3m');
  assert.equal(line('Thinking…', 'thinking', 0), 'Write the test · 0/2');
  assert.equal(line('Running a command…', 'working', 0, { tests: [{ runner: 'js', passed: 5, failed: 0 }] }), '5 ✓ · 0/2');
  assert.equal(line('Running a command…', 'working', 0, { command: 'git commit' }), 'Write the test · 0/2');
  assert.equal(line('Compacting context…', 'working', 0), 'Compacting context… · 0/2');
  assert.equal(line("The agent's own text", 'working', 0), "The agent's own text · 0/2");
  assert.equal(play([...start, [1, task('2', 'completed')]])('Writing code…', 'working', 1, { file: 'a.ts' }), 'a.ts · 1/2 · 1m');
  assert.equal(play([[0, prompt], [0, post({ todos: [1, 3], taskTitle: 'Fix it' })]])('Thinking…', 'thinking', 0), 'Fix it · 1/3');
});

test('K87: a test run that cannot be read takes the old counts away', () => {
  const line = play([[0, prompt], [0, post({ tests: [{ runner: 'node', passed: 9, failed: 0 }] })], [0, post({ work: 'test', tests: [] })], [0, done]]);
  assert.equal(line('Done!', 'done', 0), 'Done!');
});

test('K87: a prompt, or work after done, begins a new turn; an unfinished list goes on', () => {
  const edit = post({ edit: { key: '1', added: 1, removed: 0 } });
  const list = (d) => post({ todos: [d, 2] });
  assert.equal(play([[0, prompt], [0, edit], [1, done], [5, prompt], [7, done]])('Done!', 'done', 7), 'Done! · 2m');
  assert.equal(play([[0, prompt], [0, edit], [1, done], [5, edit], [7, done]])('Done!', 'done', 7), 'Done! · 📄 1 +1 −0 · 2m');
  // A tool report right behind the end still belongs to the turn.
  assert.equal(play([[0, prompt], [1, done], [1.01, edit]])('Done!', 'done', 1), 'Done! · 📄 1 +1 −0 · 1m');
  assert.equal(play([[0, prompt], [0, list(1)], [1, done], [5, prompt]])('Thinking…', 'thinking', 5), 'Thinking… · 1/2');
  assert.equal(play([[0, prompt], [0, list(2)], [1, done], [5, prompt]])('Thinking…', 'thinking', 5), 'Thinking…');
  assert.equal(play([[0, prompt], [0, post({ edit: { key: '1', added: 0, removed: 0 } })], [0, done]])('Done!', 'done', 0), 'Done! · 📄 1');
  // Compacting in the middle clears the bubble, not the counts.
  assert.equal(play([[0, prompt], [0, edit], [1, { kind: 'status', status: 'idle', hook: 'SessionStart' }], [2, done]])('Done!', 'done', 2), 'Done! · 📄 1 +1 −0 · 2m');
});

test('K87: times are whole minutes', () => {
  assert.deepEqual([59_999, MIN, 59 * MIN, 65 * MIN].map(elapsedText), ['', '1m', '59m', '1h 05m']);
});
