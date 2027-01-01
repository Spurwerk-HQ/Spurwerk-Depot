// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const assert = require('node:assert/strict');

const checkFocus = require('./accessibility.cjs');

const NAME = '007 <i> Wägelchen & "B"';
const MEASURE_STEPS = ['check', 'less', 'more', 'down', 'up', 'edit', 'locate'];

function keyboard(page, session) {
    const focus = (stop, correction) => checkFocus(page, session, stop, correction);
    const press = key => page.keyboard.press(key);
    const input = id => page.locator('#' + id);
    async function tab(...stops) {
        for (const selector of stops) {
            await press('Tab');
            const control = /^[a-z]+$/.test(selector) ? '[value="' + selector + '"]' : selector;
            assert.equal(await page.locator(control + ':focus').count(), 1, 'Expected ' + selector);
            await focus(selector);
        }
    }

    async function enter(text) {
        await press('Control+a');
        await page.keyboard.type(text);
    }

    async function submit(target = 'stage') {
        await Promise.all([page.waitForEvent('load'), press('Space')]);
        await input(target + ':focus').waitFor();
        if (target === 'stage') await focus(target);
        else await focus('#' + target, true);
        assert.equal(await page.locator('script,i').count(), 0);
        assert.equal(await page.locator('form').count(), 1);
    }

    async function backToCancel() {
        await press('Shift+Tab');
        assert.equal(await page.locator('[value=cancel]:focus').count(), 1);
        await focus('cancel');
    }

    return { page, press, input, tab, enter, submit, focus, backToCancel };
}

async function create({ page, press, input, tab, enter, submit, focus }, language) {
    const other = language === 'de-DE' ? 'en-GB' : 'de-DE';
    assert.equal(await page.locator('html').getAttribute('lang'), language);
    assert(await page.locator('[value=system]').isChecked());
    await tab('.skip', '.display summary');
    await press('Enter');
    await focus('.display summary');
    const density = '[name=density]:checked';
    const paper = '[name=paper]:checked';
    const orientation = '[name=orientation]:checked';
    await tab(density);
    assert.equal(await page.locator(density).inputValue(), 'automatic');
    for (const size of ['compact', 'comfortable', 'touch', 'automatic']) {
        await press('ArrowDown');
        await focus(density);
        const choice = page.locator(density);
        assert.equal(await choice.inputValue(), size);
        const label = await choice.locator('..').boundingBox();
        assert(label && label.y >= 0 && label.y + label.height <= page.viewportSize().height,
            'Expected the entire focused label after switching to ' + size);
    }
    await tab('system', paper);
    assert.equal(await page.locator(paper).inputValue(), 'light');
    await press('ArrowDown');
    await focus(paper);
    assert.equal(await page.locator(paper).inputValue(), 'dark');
    await tab(orientation);
    assert.equal(await page.locator(orientation).inputValue(), 'portrait');
    await press('ArrowDown');
    await focus(orientation);
    assert.equal(await page.locator(orientation).inputValue(), 'landscape');
    assert(await page.locator('[value=system]').isChecked());
    await press('Shift+Tab');
    await focus(paper);
    assert.equal(await page.locator(paper).inputValue(), 'dark');
    await press('Shift+Tab');
    await focus('system');
    await press('Shift+Tab');
    await focus(density);
    await press('Shift+Tab');
    await focus('.display summary');
    await press('Space');
    await focus('.display summary');
    await press('Shift+Tab');
    await focus('.skip');
    await press('Enter');
    await input('content:focus').waitFor();
    await tab('#designation', 'coach', 'create', 'switch');
    await submit();
    assert.equal(await page.locator('html').getAttribute('lang'), other);
    assert.equal(await page.locator('[name=category]:checked').count(), 0);
    await tab('#designation');
    await enter(NAME);
    await tab('coach', 'create', 'switch');
    await submit();
    assert.equal(await page.locator('html').getAttribute('lang'), language);
    assert.equal(await input('designation').inputValue(), NAME);
    await tab('#designation', 'coach');
    await press('ArrowRight');
    await focus('freight');
    assert(await page.locator('[value=freight]').isChecked());
    await press('ArrowLeft');
    await focus('coach');
    assert(await page.locator('[value=coach]').isChecked());
    await tab('create', 'switch');
    await submit();
    assert.equal(await page.locator('html').getAttribute('lang'), other);
    assert.equal(await input('designation').inputValue(), NAME);
    assert(await page.locator('[value=coach]').isChecked());
    await tab('#designation', 'coach', 'create', 'switch');
    await submit();
    assert.equal(await page.locator('html').getAttribute('lang'), language);
    await tab('#designation', 'coach', 'create');
    await submit();
}

async function place({ page, press, input, tab, enter, submit, focus, backToCancel }, language) {
    await tab('#length');
    await enter('1/3 in');
    await tab(...MEASURE_STEPS);
    await submit('length');
    assert.equal(await input('length').inputValue(), '1/3 in');
    assert.equal(await input('length').getAttribute('aria-invalid'), 'true');
    const local = value => language === 'de-DE' ? value.replace('.', ',') : value;
    await enter(local('208.125 mm'));
    await tab('check', 'less', 'more');
    await submit();
    assert.equal(await input('length').inputValue(), local('208.225'));
    await tab('#length', ...MEASURE_STEPS);
    await submit();
    await tab('#box');
    await enter('H0-018');
    await tab('find');
    await submit('box');
    assert.equal(await input('box').inputValue(), 'H0-018');
    await enter('H0-017');
    await tab('find');
    await submit();
    await tab('[name=override]', 'cancel', 'place');
    await press('Space');
    await page.locator('[name=override]:invalid:focus').waitFor();
    await focus('[name=override]');
    await press('Space');
    await focus('[name=override]');
    assert(await page.locator('[name=override]').isChecked());
    await tab('cancel', 'place');
    await backToCancel();
    await tab('place');
    await submit();
    await tab('undo');
    await submit();
    await tab('#length');
    await enter('3/4 in');
    await tab(...MEASURE_STEPS);
    await submit();
    await tab('#box', 'find');
    await submit();
    assert.equal(await page.getByRole('checkbox').count(), 0);
    await tab('cancel', 'place');
    await submit();
}

async function resolveConflict({ page, tab, submit, backToCancel }, language) {
    await tab('undo', 'conflict');
    await submit();
    await tab('layout');
    await submit();
    await tab('cancel', 'confirm');
    await backToCancel();
    await submit();
    await tab('layout');
    if (language === 'de-DE') await tab('workshop');
    await submit();
    await tab('cancel', 'confirm');
    await submit();
    const location = page.locator('main [role=status] strong');
    assert(await location.isVisible());
    assert.equal(await location.textContent(), language === 'de-DE' ? 'Werkstatt' : 'H0 layout');
    const result = await page.locator('main').textContent();
    assert(result.includes(NAME) && result.includes('H0-005'));
}

/** Exercises the offline session using only the keyboard for interaction. */
module.exports = async function walkthrough(page, language) {
    const session = await page.context().newCDPSession(page);
    try {
        const keys = keyboard(page, session);
        await create(keys, language);
        await place(keys, language);
        await resolveConflict(keys, language);
    } finally {
        await session.detach();
    }
};
