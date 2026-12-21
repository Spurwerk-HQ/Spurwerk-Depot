// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const assert = require('node:assert/strict');
const { test } = require('node:test');
const { frame, Trial } = require('./trial.cjs');

test('only the exact native controls can select a command', () => {
    for (const [body, command, value] of [
        ['designation=008+%26+W&category=coach&action=create', 'coach', '008 & W'],
        ['designation=A&category=freight&action=switch', 'switch-freight', 'A'],
        ['designation=&action=switch', 'switch', ''],
        ['length=3%2F4+in&action=locate', 'locate', '3/4 in'],
        ['box=H0-017&action=find', 'find', 'H0-017'],
        ['action=place', 'place', ''],
        ['override=on&action=place', 'accept', ''],
        ['override=on&action=cancel', 'cancel', ''],
        ['action=workshop', 'workshop', ''],
    ]) {
        assert.equal(frame(body), command + '\0' + value + '\0');
    }
});

test('reject ambiguous, malformed, injected and overlong submissions', () => {
    for (const body of [
        '', 'action=accept', 'action=coach', 'action=__proto__', 'action=place&extra=1',
        'action=create&designation=Demo', 'action=create&designation=x&category=bad',
        'action=place&override=no', 'action=place&override=on&override=on',
        'action=locate&box=A', 'action=edit&length=1&box=A', 'action=confirm&length=',
        'action=switch&designation=x&length=2', 'action=check&length=1&length=2',
        'action=back&box=x%00accept%00', 'action=edit&length=%0A',
        'action=edit&length=%C2%85', 'action=edit&length=%FF', 'action=edit&length=%',
        'action=place&action=cancel', 'action=edit&length=' + '%C3%BC'.repeat(129),
        'action=edit&length=' + 'x'.repeat(4096),
    ]) {
        assert.throws(() => frame(body), /Invalid form/);
    }
    const limit = 'ü'.repeat(128);
    assert.equal(frame(new URLSearchParams({action: 'edit', length: limit}).toString()),
        'edit\0' + limit + '\0');
});

test('failed transitions do not advance the replay history', () => {
    const trial = new Trial(history => {
        if (history.includes('place')) throw new Error('Rejected');
        return history;
    });
    assert.equal(trial.page(), '');
    assert.throws(() => trial.submit('action=place', trial.action), /Rejected/);
    assert.equal(trial.submit('action=switch', trial.action), 'switch\0\0');
    for (let count = 1; count < 64; count++) trial.submit('action=switch', trial.action);
    assert.throws(() => trial.submit('action=switch', trial.action), /limit/);
    assert.equal(trial.page(), 'switch\0\0'.repeat(64));
});

test('a language switch from an earlier form cannot replace a different field', () => {
    const trial = new Trial(history => history);
    const previous = trial.action;
    trial.submit('action=create&category=coach&designation=Demo', previous);
    const current = trial.action;
    assert.notEqual(current, previous);
    assert.throws(() => trial.submit('action=switch&designation=Other', previous), /Stale/);
    assert.equal(trial.action, current);
    assert.equal(trial.page(), 'coach\0Demo\0');
});
