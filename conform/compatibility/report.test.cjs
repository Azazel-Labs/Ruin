// Run after generating target/conform, or set RUIN_CONFORM_REPORT to another directory.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const {compatibilityRows} = require('./view.js');
const directory = process.env.RUIN_CONFORM_REPORT || path.join(__dirname, '../../target/conform');
const report = JSON.parse(fs.readFileSync(path.join(directory, 'results.json'), 'utf8'));
const html = fs.readFileSync(path.join(directory, 'index.html'), 'utf8');

test('font properties, named alternates and the face descriptors are supported, while the font language remains planned', () => {
  const rows = compatibilityRows(report.spec, report.compatibility);
  for (const name of ['font-feature-settings', 'font-kerning', 'font-variant', 'font-variant-ligatures',
    'font-variant-caps', 'font-variant-position', 'font-variant-numeric', 'font-variant-east-asian', 'font-variant-alternates',
    'font-variant-emoji', 'font-variation-settings', 'font-width', 'font-stretch', 'font-optical-sizing', 'font-size-adjust',
    'font-synthesis', 'font-palette']) {
    assert(report.spec.properties.some(p => p.name === name && p.inherited && p.status === 'supported'), name);
    assert(rows.some(r => r.kind === 'property' && r.name === name && ['supported', 'subset'].includes(r.status)), name);
  }
  assert(report.spec.properties.find(p => p.name === 'font').values.includes('small-caps'));
  for (const name of ['stylistic()', 'styleset()', 'character-variant()', 'swash()', 'ornaments()', 'annotation()']) {
    assert(rows.some(r => r.kind === 'function' && r.name === name && r.status === 'subset'), name);
  }
  assert(rows.some(r => r.kind === 'descriptor' && r.context === '@font-face' &&
    r.name === 'font-feature-settings' && ['supported', 'subset'].includes(r.status)));
  assert(rows.some(r => r.kind === 'descriptor' && r.context === '@font-face' &&
    r.name === 'font-language-override' && r.status === 'planned'));
});

test('generated report embeds the entire inventory and current spec without external scripts', () => {
  assert(!html.includes('/*COMPATIBILITY_JS*/'));
  assert(!html.includes('/*RESULTS*/null'));
  const start = html.indexOf('const EMBEDDED = ') + 'const EMBEDDED = '.length;
  const end = html.indexOf(';\n', start);
  const embedded = JSON.parse(html.slice(start, end));
  assert.deepEqual(embedded, report);
  const scripts = [...html.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/g)];
  assert(scripts.length);
  for (const [,code] of scripts) new vm.Script(code);
  assert.equal(report.compatibility.catalog.upstreamCounts.properties, 843);
});

test('every real property and pseudo-class appears, while gaps remain visible', () => {
  const rows = compatibilityRows(report.spec, report.compatibility);
  for (const prop of report.spec.properties) {
    assert(rows.some(r => r.kind === 'property' && r.name === prop.name &&
      r.accepted.includes(prop.values)), prop.name);
  }
  for (const name of report.spec.selectors.pseudo_classes) {
    assert(rows.some(r => r.kind === 'selector' && (r.name === name || r.name.split(' ').includes(name))), name);
  }
  for (const name of ['initial-letter', 'shape-outside']) {
    assert(rows.some(r => r.kind === 'property' && r.name === name && r.status === 'missing'), name);
  }
  assert(rows.some(r => r.kind === 'property' && r.name === 'all' && r.status === 'subset'));
  assert(rows.some(r => r.name === '-webkit-text-fill-color' && r.status === 'subset'));
  for (const name of ['-webkit-text-stroke', '-webkit-text-stroke-width', '-webkit-text-stroke-color']) {
    assert(rows.some(r => r.name === name && r.status === 'subset'), name);
  }
  assert(rows.find(r => r.name === '-webkit-text-stroke-width').note.includes('Supports discrete animation'));
  assert(rows.find(r => r.name === 'transition-behavior').note.includes('allow-discrete'));
  for (const name of ['nav-up', 'nav-right', 'nav-down', 'nav-left']) {
    assert(rows.some(r => r.kind === 'property' && r.name === name && r.status === 'subset' &&
      r.note.includes('working draft')), name);
  }
  assert.match(rows.find(r => r.name === ':lang()').note, /Inherited lang attributes/);
  for (const name of [':nth-child()', ':nth-last-child()']) {
    assert.match(rows.find(r => r.name === name).note, /strict complex-selector list \(of S\)/);
  }
  for (const name of [':is()', ':where()', ':not()']) {
    assert.match(rows.find(r => r.name === name).note, /Complex-selector lists/);
  }
  assert.match(html, /does not measure CSS feature coverage/);
  assert.match(html, /web-platform-tests/);
  if (report.standard) {
    const {tests, pass, parts} = report.standard;
    assert.equal(parts.reduce((n, p) => n + p.tests, 0), tests);
    assert.equal(parts.reduce((n, p) => n + p.pass, 0), pass);
  }
  assert.match(html, /Known behavior differences and limits/);
});


test('generated selector inventory includes both attribute case flags', () => {
  const rows = compatibilityRows(report.spec, report.compatibility);
  for (const name of ['[attr=value i]', '[attr=value s]']) {
    assert(report.spec.selectors.simple.includes(name));
    assert(rows.some(r => r.kind === 'selector' && r.name === name && r.note.includes('SVG defaults stay sensitive')));
  }
});


test('counter inventory includes properties, generated functions and the sourced draft extension', () => {
  const rows = compatibilityRows(report.spec, report.compatibility);
  for (const name of ['counter-reset', 'counter-increment', 'counter-set', 'list-style', 'list-style-type', 'list-style-position', 'list-style-image']) {
    assert(rows.some(r => r.kind === 'property' && r.name === name && r.status === 'subset'), name);
  }
  for (const name of ['counter()', 'counters()', 'reversed()']) {
    assert(rows.some(r => r.kind === 'function' && r.name.split(' ').includes(name) && r.status === 'subset'), name);
  }
  for (const name of ['::marker', '::before::marker', '::after::marker']) {
    assert(rows.some(r => r.name === name && r.status === 'subset'), name);
  }
});

test('the checked-in CSS backlog is the one this report makes', () => {
  const {backlog} = require('./backlog.js');
  const file = path.join(__dirname, '../../docs/css-backlog.md');
  assert.equal(fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n'), backlog(report),
    'docs/css-backlog.md is out of date: run node conform/compatibility/backlog.js');
});
