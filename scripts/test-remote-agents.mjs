import assert from 'node:assert/strict';
import test from 'node:test';
import { isTunnelDown, tunnelStatus } from '../src/agents/remoteAgents.ts';

const host = { target: 'me@mini', enabled: true };
const down = (state, { enabled = true, mcp = true } = {}) =>
  isTunnelDown(tunnelStatus({ ...host, enabled }, [{ target: host.target, state }], mcp));

test('K110: a dropped or failed tunnel counts as down, the other states do not', () => {
  assert.equal(down('retrying'), true);
  assert.equal(down('failed'), true);
  for (const state of ['connecting', 'connected', 'off']) assert.equal(down(state), false, state);
});

test('K110: a machine switched off, or the MCP server off, is never down', () => {
  assert.equal(down('failed', { enabled: false }), false);
  assert.equal(down('failed', { mcp: false }), false);
});

test("K110: a machine without a status yet is connecting, whatever another machine's state", () => {
  const status = tunnelStatus(host, [{ target: 'me@other', state: 'failed' }], true);
  assert.deepEqual(status, { target: 'me@mini', state: 'connecting' });
  assert.equal(isTunnelDown(status), false);
});
