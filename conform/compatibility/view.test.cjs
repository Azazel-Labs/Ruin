const test = require('node:test');
const assert = require('node:assert/strict');
const {compatibilityRows, filterCompatibility} = require('./view.js');
const catalog = require('./catalog.json');
const audit = require('./audit.json');
const baseline = require('./baseline.json');
const spec = {
  properties: [{name: 'width', status: 'supported', values: '<length> | auto', group: 'box'},
    {name: 'effect', status: 'supported', values: 'none | <custom-ident>#', group: 'paint'}],
  selectors: {pseudo_classes: [':hover', ':nth-child()', ':is()'], simple: ['type', '*', '.class', '[attr=value i]', '[attr=value s]']},
  custom_properties: '--name: value; var(--name)'
};
const data = {catalog, audit, baseline, properties: {width: {status: 'subset', note: 'Value subset.'}}};
const rows = compatibilityRows(spec, data);
const find = (kind, name) => rows.find(r => r.kind === kind && r.name === name);

test('linear easing coverage includes its recorded browser differences', () => {
  assert.equal(find('function', 'linear()').status, 'subset');
  assert(audit.differences.some(d => d.name === 'Easing discontinuities and constant curves'));
});

test('every upstream feature survives the merge, including missing and duplicate-context definitions', () => {
  for (const feature of catalog.features) {
    assert(rows.some(r => r.kind === feature.kind && r.name === feature.name && r.context === feature.context &&
      JSON.stringify(r.definitions) === JSON.stringify(feature.definitions)), feature.name);
  }
  assert.equal(find('property', 'writing-mode').status, 'missing');
  assert.equal(find('property', 'width').accepted, '<length> | auto');
  const repeats = rows.filter(r => r.kind === 'function' && r.name === 'repeat()');
  assert.equal(repeats.length, 2);
  assert.deepEqual(repeats.map(r => r.status).sort(), ['missing', 'subset']);
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@font-palette-values' && r.name === 'font-family').status, 'missing');
});

test('selectors, units, extensions and semantics have independent status', () => {
  assert.equal(find('selector', ':hover').status, 'subset');
  assert.equal(find('selector', ':has()').status, 'supported');
  assert.match(find('selector', ':lang()').note, /Inherited lang attributes/);
  for (const name of [':nth-child()', ':nth-last-child()']) {
    assert.match(find('selector', name).note, /strict complex-selector list \(of S\)/);
  }
  for (const name of [':is()', ':where()', ':not()']) {
    assert.match(find('selector', name).note, /Complex-selector lists/);
    assert(!find('selector', name).note.includes('Compound-selector lists only'));
  }
  assert.match(find('selector', ':nth-of-type()').note, /do not accept an of S filter/);
  assert.equal(find('at-rule', '@media').status, 'subset');
  assert.equal(find('at-rule', '@container').status, 'subset');
  assert.equal(find('at-rule', '@font-face').status, 'subset');
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@font-face' && r.name === 'font-display').status, 'difference');
  assert.equal(find('media-feature', 'width').status, 'subset');
  assert.match(find('media-feature', 'orientation').note, /squares are portrait/);
  assert.equal(find('at-rule', '@supports').status, 'subset');
  assert.equal(find('function', 'selector()').status, 'subset');
  assert.match(find('function', 'selector()').definitions[0].href, /css-conditional-4/);
  assert.equal(find('unit', 'cqw').status, 'subset');
  assert.equal(find('syntax', '!important').status, 'subset');
  assert.equal(find('syntax', 'revert-layer').status, 'subset');
  assert.equal(find('property', 'effect').status, 'extension');
  assert.equal(find('grammar', 'length').status, 'reference');
  assert.equal(rows.filter(r => r.name === 'flex-line-count').length, 1);
  for (const group of audit.groups) for (const name of group.names) {
    assert(rows.some(r => r.kind === group.kind && r.name === name && r.status === group.status &&
      (!group.module || r.definitions.some(d => (d.href || '').includes(group.module)))), `unused audit: ${name}`);
  }
});

test('filters search gaps, standardized values, modules and hidden entries without dropping matches', () => {
  assert(filterCompatibility(rows, {query: 'sticky', kind: 'property'}).some(r => r.name === 'position'));
  assert(filterCompatibility(rows, {query: 'css-grid', kind: 'function'}).some(r => r.name === 'repeat()'));
  const gaps = filterCompatibility(rows, {status: 'gaps'});
  assert(gaps.some(r => r.name === 'writing-mode'));
  assert(!gaps.some(r => r.kind === 'property' && r.name === 'width'));
  assert.equal(filterCompatibility(rows).length, rows.length);
  assert.equal(filterCompatibility(rows, {query: 'no-such-css-feature-xyz'}).length, 0);
});

test('all categories render, including descriptor contexts stored as strings', (t) => {
  const elements = new Map();
  global.$ = id => {
    if (!elements.has(id)) elements.set(id, {value: id === 'cov-kind' ? 'property' : '', checked: true,
      innerHTML: '', textContent: '', querySelectorAll: () => [], scrollIntoView() {},
      insertAdjacentHTML(_where, html) { this.innerHTML += html; },
      addEventListener(name, handler) { this[name] = handler; }});
    return elements.get(id);
  };
  global.esc = value => String(value).replace(/[&<>"]/g, c => ({'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;'})[c]);
  t.after(() => {delete global.$; delete global.esc;});
  require('./view.js').renderCompatibility(spec, data);
  assert.equal(($('compat-body').innerHTML.match(/<tr>/g) || []).length, rows.length);
  assert.match($('compat-body').innerHTML, /@font-face/);
  assert.match($('compat-body').innerHTML, /&lt;length&gt;/);
  $('compat-query').value = 'no-such-feature-xyz';
  $('compat-query').input();
  assert.match($('compat-body').innerHTML, /No matching entries/);
  $('compat-reset').click();
  assert.equal(($('compat-body').innerHTML.match(/<tr>/g) || []).length, rows.length);
  assert.match($('cov-pct').textContent, /^\d+%$/);
  assert.match($('cov-modules').innerHTML, /Writing modes/);
});


test('rows say whether every browser ships them, and the gaps can be narrowed to those', () => {
  const {filterCompatibility, shipsText} = require('./view.js');
  assert.equal(find('property', 'width').ships, 'high');
  assert.equal(find('selector', ':has()').ships, 'high');
  assert.equal(find('at-rule', '@font-face').ships, 'high');
  assert.equal(find('property', 'text-fit').ships, 'limited');
  assert.match(shipsText(find('property', 'width')).label, /^In every browser since \d{4}$/);
  assert.match(shipsText(find('property', 'text-fit')).versions, /Chrome \d+/);
  const modern = filterCompatibility(rows, {status: 'gaps', ships: 'everywhere'});
  assert(modern.some(r => r.kind === 'at-rule' && r.name === '@font-feature-values'));
  assert(!modern.some(r => r.kind === 'at-rule' && r.name === '@font-face'));
  assert(!modern.some(r => r.kind === 'at-rule' && r.name === '@container'));
  assert(!modern.some(r => r.kind === 'selector' && r.name === ':has()'));
  assert(modern.every(r => ['high', 'low'].includes(r.ships) && r.status !== 'subset'));
  assert(filterCompatibility(rows, {ships: 'unknown'}).every(r => !r.ships));
  // Media features are rated as the audit has them, not as @media descriptors nobody implements.
  const media = rows.find(r => r.kind === 'descriptor' && r.context === '@media' && r.name === 'prefers-color-scheme');
  assert.equal(media.status, find('media-feature', 'prefers-color-scheme').status);
  assert.equal(find('media-feature', 'width').ships, 'high');
});

test('attribute case flags and HTML defaults have current compatibility entries', () => {
  for (const name of ['[attr=value i]', '[attr=value s]']) {
    const row = find('selector', name);
    assert.equal(row.status, 'subset');
    assert.match(row.note, /HTML default value casing/);
    assert.match(row.note, /SVG defaults stay sensitive/);
    assert(!row.note.includes('flags and namespaces are not implemented'));
  }
});

test('cascade layers and layer rollback are visible with their remaining syntax gaps', () => {
  const layer = find('at-rule', '@layer');
  assert.equal(layer.status, 'subset');
  assert.match(layer.note, /Names support CSS escapes/);
  assert.equal(find('syntax', 'CSS escapes').status, 'subset');
  assert.equal(find('syntax', 'revert-layer').status, 'subset');
});


test('sibling combinators are supported independently of column combinators', () => {
  assert.equal(find('selector', '+').status, 'subset');
  assert.equal(find('selector', '~').status, 'subset');
  assert.equal(find('selector', '||').status, 'excluded');
});


test('nested marker selectors have sourced entries and explicit counter differences', () => {
  for (const name of ['::before::marker', '::after::marker']) {
    const row = find('selector', name);
    assert.equal(row.status, 'subset');
    assert.match(row.definitions[0].href, /css-pseudo-4/);
  }
  assert(audit.differences.some(d => d.name.startsWith('Generated list-item counters')));
});


test('named counter rules expose implemented descriptors and retain their gaps', () => {
  assert.equal(find('at-rule', '@counter-style').status, 'subset');
  for (const name of ['system','symbols','additive-symbols','negative','prefix','suffix','range','fallback']) {
    const descriptor = rows.find(r => r.kind === 'descriptor' && r.context === '@counter-style' && r.name === name);
    assert.equal(descriptor.status, 'subset', name);
  }
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@counter-style' && r.name === 'pad').status, 'planned');
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@counter-style' && r.name === 'speak-as').status, 'missing');
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@font-palette-values' && r.name === 'font-family').status, 'missing');
});

test('predefined counter coverage lists its standard version and browser differences', () => {
  const grammar = find('grammar', 'counter-style-name');
  assert.equal(grammar.status, 'subset');
  assert.match(grammar.note, /55 predefined names/);
  assert.match(grammar.note, /Newer draft names/);
  assert.match(find('property', 'list-style-type').note, /live alias\/fallback dependencies/);
  assert(audit.differences.some(d => d.name === 'Predefined counter ranges and glyphs'));
});

test('coverage bars count each module once per feature, without its level', () => {
  const {moduleCoverage, moduleOf} = require('./view.js');
  assert.equal(moduleOf(find('property', 'writing-mode')), 'css-writing-modes');
  const {total, modules} = moduleCoverage(rows, {kind: 'property', everywhere: false});
  assert.equal(modules.reduce((n, m) => n + m.n, 0), total.n);
  assert.equal(total.n, total.supported + total.differs + total.planned + total.excluded + total.missing);
  const writing = modules.find(m => m.module === 'css-writing-modes');
  assert(writing.missing > 0);
  assert(!modules.some(m => /-\d+$/.test(m.module)));
  const everywhere = moduleCoverage(rows, {kind: 'property'}).total.n;
  assert(everywhere > 0 && everywhere < total.n);
});
