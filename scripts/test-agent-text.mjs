import assert from 'node:assert/strict';
import test from 'node:test';
import { agentIcon } from '../src/agents/agentText.ts';

test('K83: each kind of work has its own icon', () => {
  const texts = ['Writing code…', 'Running a command…', 'Reading code…', 'Looking things up…', 'Searching the project…',
    'Working with helpers…', 'Handing out subtasks…', 'Using a tool…', 'Working on it…', 'Planning the code…',
    'Updating the to-do list…', 'Using a skill…', 'Using an MCP tool…', 'Compacting context…', 'A helper started', 'API error'];
  assert.equal(new Set(texts.map((t) => agentIcon(t, 'working'))).size, texts.length);
});

test("K83: an agent's own text takes the tool's icon while it works, else the status icon", () => {
  assert.equal(agentIcon('3/8 · Fix login', 'working', 'edit'), agentIcon('Writing code…', 'working'));
  assert.equal(agentIcon('3/8 · Fix login', 'working'), agentIcon('Working on it…', 'working'));
  assert.equal(agentIcon('A tool failed', 'error', 'edit'), '❌');
  assert.equal(agentIcon('Waiting for your OK', 'waiting', 'command'), '⏳');
  assert.equal(agentIcon('Done!', 'done'), '✅');
});
