// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

'use strict';

const { readFileSync } = require('node:fs');
const { join, resolve, isAbsolute } = require('node:path');
const { wagon } = require('./trial.cjs');

const FORM_URL = 'https://depot.invalid/wagon.html';
const STYLE_URL = new URL('theme.css', FORM_URL).href;
const SESSION_MS = 15 * 60 * 1000;
const HEADERS = {
    'Cache-Control': 'no-store',
    'Content-Security-Policy': "default-src 'none'; style-src 'self'; font-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
    'Permissions-Policy': 'camera=(), microphone=(), geolocation=()',
    'Referrer-Policy': 'same-origin',
};

function galleryAssets(work) {
    const read = name => readFileSync(join(work, 'gallery', name));
    const fonts = new Map([
        'NotoSans-Regular.ttf', 'NotoSans-SemiBold.ttf', 'NotoSansMono-Regular.ttf',
    ].map(name => [new URL(name, FORM_URL).href, read(name)]));
    return { fonts, style: read('theme.css') };
}

function reply(request, trial, { fonts, style }) {
    if (request.method() === 'GET' && request.url() === STYLE_URL
        && request.resourceType() === 'stylesheet') {
        return { headers: HEADERS, contentType: 'text/css', body: style };
    }
    if (request.method() === 'GET' && request.resourceType() === 'font' && fonts.has(request.url())) {
        return { headers: HEADERS, contentType: 'font/ttf', body: fonts.get(request.url()) };
    }
    if (!request.isNavigationRequest()) return null;
    const target = new URL(trial.action, FORM_URL);
    const type = 'application/x-www-form-urlencoded';
    let body;
    if (request.method() === 'GET' && request.url() === FORM_URL) {
        body = trial.page();
    } else if (request.method() === 'POST' && request.headers()['content-type'] === type
        && request.headers().origin === target.origin && request.url() === target.href) {
        body = trial.submit(request.postData(), target.pathname.slice(1) + target.search);
    } else {
        return null;
    }
    const marker = 'action="wagon.html"';
    if (!body.includes(marker)) throw new Error('Missing trial form');
    body = body.replace(marker, 'action="' + trial.action + '"');
    return { headers: HEADERS, contentType: 'text/html; charset=utf-8', body };
}

async function run(chromium, work, mode, language, channel) {
    const assets = galleryAssets(work);
    const binary = join(work, 'workspace', 'debug', 'spwk-depot-gallery.exe');
    const trial = wagon(binary, language);
    const browser = await chromium.launch({
        channel,
        headless: mode === '--check',
        args: ['--disable-background-networking', '--disable-sync', '--no-first-run',
            '--disable-component-update', '--host-resolver-rules=MAP * ~NOTFOUND'],
    });
    try {
        const context = await browser.newContext({
            offline: true,
            serviceWorkers: 'block',
            javaScriptEnabled: false,
            acceptDownloads: false,
            permissions: [],
            viewport: mode === '--check' ? { width: 320, height: 780 } : null,
        });
        const page = await context.newPage();
        let refused = false;
        await context.route('**/*', async route => {
            const request = route.request();
            try {
                if (request.frame() === page.mainFrame()) {
                    const response = reply(request, trial, assets);
                    if (response) return await route.fulfill(response);
                }
            } catch (error) {
                console.error('Rejected offline form or response:', error.name);
            }
            if (!refused) {
                refused = true;
                console.error('Blocked offline request:', request.isNavigationRequest() ? 'navigation' : 'resource');
            }
            await route.abort('blockedbyclient');
        });
        page.setDefaultTimeout(5000);
        const [sheet] = await Promise.all([page.waitForResponse(STYLE_URL), page.goto(FORM_URL)]);
        if (mode === '--check') {
            const css = await sheet.body();
            for (const name of ['layout.css', 'publication.css']) {
                if (!css.includes(readFileSync(resolve(__dirname, '../../assets', name)))) {
                    throw new Error('Missing Flieder asset: ' + name);
                }
            }
            await require('./walkthrough.cjs')(page, language);
            await Promise.all([
                page.waitForEvent('close', { timeout: SESSION_MS }),
                page.close({ runBeforeUnload: true }),
            ]);
        } else {
            console.log('Synthetic data only. Close the test tab to finish.');
            await page.waitForEvent('close', { timeout: SESSION_MS });
        }
        if (refused) throw new Error('Rejected request');
    } finally {
        try {
            await browser.close();
        } catch (error) {
            console.error('Browser shutdown failed:', error.name);
            throw error;
        }
    }
    if (mode === '--check') console.log(channel, browser.version(), language, 'passed');
}

async function main() {
    const [mode, language, channel, work] = process.argv.slice(2);
    if (process.platform !== 'win32' || process.arch !== 'x64'
        || process.version !== 'v26.15.1' || process.argv.length !== 6
        || !['--manual', '--check'].includes(mode) || !['chrome', 'msedge'].includes(channel)
        || !isAbsolute(work) || work !== process.env.TEMP || work !== process.env.TMP) {
        throw new Error('Invalid test environment');
    }
    const root = join(work, 'package');
    const info = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
    if (info.name !== 'playwright-core' || info.version !== '1.66.1') {
        throw new Error('Unexpected browser tools');
    }
    await run(require(root).chromium, work, mode, language, channel);
}

main().catch(error => {
    console.error('Offline wagon test stopped. Check setup, session limits and form input.', error.name);
    process.exitCode = 1;
});
