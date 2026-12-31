// Records what web-platform-tests read with `getComputedStyle()`, and what a browser answered: each test's name, whether
// it passed, and for each read the page as it was, the element, the property and the value. See README.md.
//
//   node conform/wpt-reads/record.js <wpt checkout> <recording> <test.html>...

const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const [root, recording, ...files] = process.argv.slice(2);
if (!files.length) {
  console.error('usage: record.js <wpt checkout> <recording> <test.html>...');
  process.exit(2);
}

/** Runs in the page before its own scripts. */
function record() {
  const reads = [];
  window.__tests = [];
  let edited = false;

  // The element's place: its index among its parent's children, from the root down.
  const placeOf = (element) => {
    const place = [];
    while (element && element !== document.documentElement) {
      if (!element.parentNode) return null;
      place.unshift([...element.parentNode.children].indexOf(element));
      element = element.parentElement;
    }
    return element ? place : null;
  };

  // The page as HTML, its scripts emptied, and its sheets as they are after what scripts did to their rules.
  const page = () => {
    const copy = document.documentElement.cloneNode(true);
    const copies = copy.querySelectorAll('style');
    document.querySelectorAll('style').forEach((style, i) => {
      if (edited && style.sheet) copies[i].textContent = [...style.sheet.cssRules].map((r) => r.cssText).join('\n');
    });
    copy.querySelectorAll('script').forEach((s) => (s.textContent = ''));
    copy.querySelectorAll('template').forEach((t) => (t.innerHTML = ''));
    return '<!DOCTYPE html>' + copy.outerHTML;
  };

  for (const name of ['CSSStyleSheet', 'CSSGroupingRule', 'CSSKeyframesRule', 'CSSFunctionRule']) {
    for (const method of ['insertRule', 'deleteRule']) {
      const type = window[name] && window[name].prototype;
      if (!type || !Object.hasOwn(type, method)) continue;
      const real = type[method];
      type[method] = function (...args) {
        edited = true;
        return real.apply(this, args);
      };
    }
  }
  const selector = Object.getOwnPropertyDescriptor(CSSStyleRule.prototype, 'selectorText');
  Object.defineProperty(CSSStyleRule.prototype, 'selectorText', {
    ...selector,
    set(text) {
      edited = true;
      selector.set.call(this, text);
    },
  });

  const real = window.getComputedStyle;
  const note = (element, pseudo, property, value) => {
    const place = placeOf(element);
    reads.push({ html: place ? page() : '', place, pseudo: pseudo || '', property, value });
    return value;
  };
  window.getComputedStyle = (element, pseudo) =>
    new Proxy(real.call(window, element, pseudo), {
      get(style, key) {
        if (key === 'getPropertyValue') return (name) => note(element, pseudo, name, style.getPropertyValue(name));
        const value = style[key];
        if (typeof value === 'function') return value.bind(style);
        if (typeof key !== 'string' || typeof value !== 'string') return value;
        const name = key.startsWith('--') ? key : key.replace(/[A-Z]/g, (c) => '-' + c.toLowerCase());
        return note(element, pseudo, name, value);
      },
    });

  // Called once testharness.js has defined them.
  window.__wrapTests = () => {
    for (const kind of ['test', 'promise_test']) {
      const real = window[kind];
      window[kind] = function (run, name, ...rest) {
        const wrapped = function (t) {
          const from = reads.length;
          const done = () => window.__tests.push({ name: t.name, reads: reads.slice(from) });
          const result = run.call(this, t);
          if (result && result.then) {
            return result.then((value) => {
              done();
              return value;
            });
          }
          done();
          return result;
        };
        return real.call(this, wrapped, name, ...rest);
      };
    }
  };
}

const REPORT = `__wrapTests();
add_completion_callback((tests) => {
  window.__done = tests.map((t) => ({ name: t.name, status: t.status }));
});`;

const TYPES = { '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' };

(async () => {
  const browser = await chromium.launch({ args: ['--enable-experimental-web-platform-features'] });
  let out = '';
  for (const file of files) {
    const tab = await browser.newPage({ viewport: { width: 800, height: 600 } });
    await tab.addInitScript(record);
    await tab.route('**/*', (route) => {
      const wanted = path.join(root, decodeURIComponent(new URL(route.request().url()).pathname));
      if (!fs.existsSync(wanted)) return route.fulfill({ status: 404, body: '' });
      const report = wanted.endsWith('testharnessreport.js');
      const contentType = TYPES[path.extname(wanted)] || 'text/html';
      return route.fulfill({ body: report ? REPORT : fs.readFileSync(wanted), contentType });
    });
    await tab.goto('http://wpt.test/' + file).catch(() => {});
    await tab.waitForFunction('window.__done', null, { timeout: 15000 }).catch(() => {});
    const read = await tab
      .evaluate(() => ({ done: window.__done || [], tests: window.__tests }))
      .catch((e) => console.error(`${file}: left out, as the browser failed: ${e.message.split('\n')[0]}`));
    if (!read) continue;
    const { done, tests } = read;
    const passed = new Set(done.filter((t) => t.status === 0).map((t) => t.name));
    // Control characters part what's written, as none is in a page.
    for (const test of tests) {
      out += '\x1d' + [file, test.name, passed.has(test.name) ? 'pass' : 'fail'].join('\x1f');
      for (const r of test.reads) {
        out += '\x1e' + [r.place ? r.place.join(',') : 'none', r.pseudo, r.property, r.value, r.html].join('\x1f');
      }
    }
    console.error(`${file}: ${passed.size} of ${done.length} pass in the browser`);
    await tab.close();
  }
  await browser.close();
  fs.writeFileSync(recording, out);
})();
