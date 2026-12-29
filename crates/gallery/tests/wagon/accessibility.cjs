// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const assert = require('node:assert/strict');

function property(node, key) {
    return node.properties?.find(entry => entry.name === key)?.value.value;
}

function normalise(text) {
    return text.replace(/\s+/gu, ' ').trim();
}

async function visibleText(locator) {
    assert(await locator.isVisible(), 'Expected visible text');
    const text = normalise(await locator.innerText());
    assert(text, 'Expected a non-empty label or description');
    return text;
}

async function checkTextField(page, node, field, correction) {
    const id = await field.getAttribute('id');
    const label = await visibleText(page.locator('label[for="' + id + '"]'));
    assert.equal(node.role.value, 'textbox');
    assert.equal(normalise(node.name.value), label);
    assert((node.value?.value ?? '') === await field.inputValue(), 'Field value mismatch');
    assert.equal(property(node, 'required'), id !== 'length');
    if (id === 'designation') return;
    const hint = await visibleText(page.locator('#hint'));
    if (correction) {
        const error = await visibleText(page.locator('#result'));
        assert.equal(property(node, 'invalid'), 'true');
        assert.equal(normalise(node.description.value), hint + ' ' + error);
    } else {
        assert.equal(normalise(node.description.value), hint);
    }
}

/** Checks the focused browser node against the visible control and its current state. */
module.exports = async function checkFocus(page, session, stop, correction = false) {
    const { nodes } = await session.send('Accessibility.getFullAXTree');
    // Chromium also marks the containing document as focused.
    const focused = nodes.filter(node => !node.ignored && node.role.value !== 'RootWebArea'
        && property(node, 'focused') === true);
    assert.equal(focused.length, 1, 'Expected one accessible focus target at ' + stop);
    const [node] = focused;
    const field = page.locator(':focus');
    if (stop === '#paper') {
        assert.equal(node.role.value, 'combobox');
        assert.equal(normalise(node.name.value), await visibleText(page.locator('label[for=paper]')));
        assert.equal(node.value.value, await field.locator('option:checked').textContent());
        return;
    }
    if (stop.startsWith('#')) return checkTextField(page, node, field, correction);
    const override = stop === '[name=override]';
    const radio = ['coach', 'freight', 'system'].includes(stop);
    const label = override || radio ? field.locator('..') : field;
    assert.equal(normalise(node.name.value), await visibleText(label));
    if (override || radio) {
        assert.equal(node.role.value, radio ? 'radio' : 'checkbox');
        assert.equal(property(node, 'checked'), String(await field.isChecked()));
    } else if (stop === '.display summary') {
        assert.equal(node.role.value, 'DisclosureTriangle');
        assert.equal(property(node, 'expanded'), await page.locator('.display[open]').count() === 1);
    } else if (stop === '.skip') {
        assert.equal(node.role.value, 'link');
    } else if (stop === 'stage') {
        assert.equal(node.role.value, 'heading');
        assert.equal(property(node, 'level'), 1);
    } else {
        assert.equal(node.role.value, 'button');
    }
    if (stop === 'place' || override || stop === 'confirm') {
        const description = page.locator(stop === 'confirm' ? '#effect' : '#decision');
        assert.equal(normalise(node.description.value), await visibleText(description));
    }
};
