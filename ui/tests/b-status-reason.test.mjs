// Pure Server-status classification for the A-side B-connection refresh line.
// No browser, bridge or device is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import {bStatusProblem, bOnlineState} from '../../a-side/source/template/webroot/modern.js';

const online = device => JSON.stringify({status:'ok', online_b_devices:[{device_id:device}]});

test('invalid JSON reports a parse problem', () => {
  assert.equal(bOnlineState('not json', 'b-one'), 'unknown');
  assert.match(bStatusProblem('not json', 'b-one'), /JSON/);
});

test('a non-ok status reports the status value', () => {
  const body = JSON.stringify({status:'error', online_b_devices:[{device_id:'b-one'}]});
  assert.equal(bOnlineState(body, 'b-one'), 'unknown');
  assert.match(bStatusProblem(body, 'b-one'), /error/);
});

test('a missing device list is malformed', () => {
  const body = JSON.stringify({status:'ok'});
  assert.match(bStatusProblem(body, 'b-one'), /malformed|格式/);
});

test('an entry without a string device_id is malformed', () => {
  const body = JSON.stringify({status:'ok', online_b_devices:[{device_id:7}]});
  assert.match(bStatusProblem(body, 'b-one'), /malformed|格式/);
  const noId = JSON.stringify({status:'ok', online_b_devices:[{battery_percent:50}]});
  assert.match(bStatusProblem(noId, 'b-one'), /malformed|格式/);
});

test('a valid online reply has no problem', () => {
  assert.equal(bOnlineState(online('b-one'), 'b-one'), 'online');
  assert.equal(bStatusProblem(online('b-one'), 'b-one'), '');
});

test('a valid reply without the device means offline, not a problem', () => {
  assert.equal(bOnlineState(online('b-two'), 'b-one'), 'offline');
  assert.equal(bStatusProblem(online('b-two'), 'b-one'), '');
  const empty = JSON.stringify({status:'ok', online_b_devices:[]});
  assert.equal(bStatusProblem(empty, 'b-one'), '');
});

test('problems never include response body content', () => {
  const secret = 'secret-token-value';
  const body = JSON.stringify({status:secret, online_b_devices:'x'});
  assert.ok(!bStatusProblem(body, 'b-one').includes('online_b_devices'));
  assert.ok(!bStatusProblem('garbage ' + secret, 'b-one').includes(secret));
});
