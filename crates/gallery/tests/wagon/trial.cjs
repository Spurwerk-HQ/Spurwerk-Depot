// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const { spawnSync } = require('node:child_process');

const MAX_ACTIONS = 64;
const FIELD_BYTES = 256;
const FORM_BYTES = 1024;
const MAX_OUTPUT = 1024 * 1024;
const DEADLINE_MS = 45_000;
const lengthActions = new Set(['check', 'less', 'more', 'up', 'down', 'edit', 'locate', 'switch']);
const reviews = new Set(['place', 'cancel', 'undo', 'conflict', 'layout', 'workshop', 'confirm', 'switch']);

function check(valid) {
    if (!valid) throw new Error('Invalid form');
}

function command(fields) {
    const action = fields.get('action');
    const category = fields.get('category');
    if (fields.has('designation')) {
        check(fields.size === (category === null ? 2 : 3));
        check(category === null || category === 'coach' || category === 'freight');
        if (action === 'create' && category) return [category, fields.get('designation')];
        check(action === 'switch');
        return [category ? 'switch-' + category : action, fields.get('designation')];
    }
    if (fields.has('length')) {
        check(fields.size === 2 && lengthActions.has(action));
        return [action, fields.get('length')];
    }
    if (fields.has('box')) {
        check(fields.size === 2 && ['find', 'back', 'switch'].includes(action));
        return [action, fields.get('box')];
    }
    if (fields.has('override')) {
        check(fields.size === 2 && fields.get('override') === 'on');
        check(['place', 'cancel', 'switch'].includes(action));
        return [action === 'place' ? 'accept' : action, ''];
    }
    check(fields.size === 1 && reviews.has(action));
    return [action, ''];
}

/** Translates one canonical native form submission into a bounded Rust input pair. */
function frame(body) {
    check(typeof body === 'string' && body.length <= FORM_BYTES);
    const fields = new URLSearchParams(body);
    check(fields.toString() === body && new Set(fields.keys()).size === fields.size);
    const [action, value] = command(fields);
    check(!/\p{Cc}/u.test(value) && Buffer.byteLength(value) <= FIELD_BYTES);
    return action + '\0' + value + '\0';
}

/** Replays only complete accepted actions, with no child process between submissions. */
class Trial {
    #render;
    #history = '';
    #count = 0;

    constructor(render) {
        this.#render = render;
    }

    page() {
        return this.#render(this.#history, this.#count);
    }

    get action() {
        return 'wagon.html?step=' + this.#count;
    }

    submit(body, action) {
        if (action !== this.action) throw new Error('Stale form');
        if (this.#count >= MAX_ACTIONS) throw new Error('Action limit reached');
        const next = this.#history + frame(body);
        const html = this.#render(next, this.#count + 1);
        this.#history = next;
        this.#count++;
        return html;
    }
}

/** Runs the synthetic gallery once and returns only its final response. */
function wagon(binary, language) {
    if (!['de-DE', 'en-GB'].includes(language)) throw new Error('Unsupported language');
    return new Trial((input, count) => {
        const child = spawnSync(binary, ['--wagon-trial', language], {
            input, windowsHide: true, timeout: DEADLINE_MS, maxBuffer: MAX_OUTPUT,
        });
        if (child.error || child.status !== 0) throw new Error('Gallery rejected the session');
        const pages = new TextDecoder('utf-8', { fatal: true }).decode(child.stdout).split('\0');
        if (pages.length !== count + 2 || pages.at(-1) !== '' || !pages.at(-2)) {
            throw new Error('Incomplete gallery response');
        }
        return pages.at(-2);
    });
}

module.exports = { frame, Trial, wagon };
