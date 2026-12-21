// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const assert = require('node:assert/strict');

/** Exercises the manual adapter with native input and keyboard activation. */
module.exports = async function walkthrough(page, language) {
    const input = id => page.locator('#' + id);
    async function submit(action, target = 'stage') {
        const button = page.locator('button[value="' + action + '"]');
        await button.focus();
        await Promise.all([page.waitForEvent('load'), page.keyboard.press('Space')]);
        await page.locator('#' + target + ':focus').waitFor();
        assert.equal(await page.locator('script,i').count(), 0);
        assert.equal(await page.locator('form').count(), 1);
    }

    assert.equal(await page.locator('html').getAttribute('lang'), language);
    assert(await page.locator('[value=dark]').isChecked());
    const name = '007 <i> Wägelchen & "B"';
    await input('designation').fill(name);
    await page.locator('[value=coach]').check();
    await submit('switch');
    assert.equal(await input('designation').inputValue(), name);
    assert(await page.locator('[value=coach]').isChecked());
    await submit('switch');
    await submit('create');
    await input('length').fill('1/3 in');
    await submit('locate', 'length');
    assert.equal(await input('length').inputValue(), '1/3 in');
    assert.equal(await input('length').getAttribute('aria-invalid'), 'true');
    const local = value => language === 'de-DE' ? value.replace('.', ',') : value;
    await input('length').fill(local('208.125 mm'));
    await submit('more');
    assert.equal(await input('length').inputValue(), local('208.225'));
    await submit('locate');
    await input('box').fill('H0-018');
    await submit('find', 'box');
    assert.equal(await input('box').inputValue(), 'H0-018');
    await input('box').fill('H0-017');
    await submit('find');
    await page.locator('[value=place]').click();
    await page.locator('input:invalid:focus').waitFor();
    await page.keyboard.press('Space');
    await submit('place');
    await submit('undo');
    await input('length').fill('3/4 in');
    await submit('locate');
    await submit('find');
    assert.equal(await page.getByRole('checkbox').count(), 0);
    await submit('place');
    await submit('conflict');
    await submit('layout');
    await submit('cancel');
    const destination = language === 'de-DE' ? 'workshop' : 'layout';
    await submit(destination);
    await submit('confirm');
    const location = page.locator('main [role=status] strong');
    assert(await location.isVisible());
    assert.equal(await location.textContent(), language === 'de-DE' ? 'Werkstatt' : 'H0 layout');
    const result = await page.locator('main').textContent();
    assert(result.includes(name) && result.includes('H0-005'));
};
