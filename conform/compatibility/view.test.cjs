const test = require('node:test');
const assert = require('node:assert/strict');
const {compatibilityRows, filterCompatibility, proposalHtml} = require('./view.js');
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
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@font-palette-values' && r.name === 'font-family').status, 'subset');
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

test('every addition names the closest proposal for CSS, or says that there is none', () => {
  const link = (href, label) => `<a href="${href}">${label}</a>`;
  for (const addition of audit.additions) {
    assert('proposal' in addition, `${addition.name} needs a proposal, or null when there is none`);
    const {proposal} = addition;
    const html = proposalHtml(addition, link, String);
    if (!proposal) {
      assert.match(html, /No proposal/);
      continue;
    }
    for (const part of ['name', 'href', 'stage', 'differs']) assert(proposal[part], `${addition.name}: ${part}`);
    assert.match(proposal.href, /^https:\/\//);
    assert(html.includes(proposal.href) && html.includes(proposal.differs), addition.name);
    assert.deepEqual(find(addition.kind, addition.name).definitions, [{href: proposal.href}]);
  }
  assert.equal(proposalHtml(audit.differences[0], link, String), '');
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
    if (!elements.has(id)) elements.set(id, {value: {'cov-kind': 'property', 'cov-ships': 'everywhere'}[id] || '', checked: false,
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
  assert.match($('cov-summary').textContent, /that every major browser ships/);
  $('cov-ships').value = 'most';
  $('cov-ships').input();
  assert.match($('cov-summary').textContent, /that most major browsers ship/);
  $('compat-most').click();
  assert.equal($('compat-unprefixed').checked, true);
  assert(!/<code>-webkit-/.test($('compat-body').innerHTML));
  assert.match($('compat-body').innerHTML, /In 3 of 4 browsers|In every browser/);
  $('cov-ships').value = 'half';
  $('cov-ships').input();
  assert.match($('cov-summary').textContent, /that at least half the major browsers ship/);
  $('compat-half').click();
  assert.equal($('compat-ships').value, 'half');
  assert.match($('compat-body').innerHTML, /In 2 of 4 browsers/);
  $('compat-reset').click();
  assert.equal($('compat-unprefixed').checked, false);
  assert.match($('compat-body').innerHTML, /<code>-webkit-/);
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
  assert(modern.some(r => r.kind === 'at-rule' && r.name === '@view-transition'));
  assert(!modern.some(r => r.kind === 'at-rule' && r.name === '@font-face'));
  assert(!modern.some(r => r.kind === 'at-rule' && r.name === '@container'));
  assert(!modern.some(r => r.kind === 'selector' && r.name === ':has()'));
  assert(modern.every(r => ['high', 'low'].includes(r.ships) && r.status !== 'subset'));
  assert(filterCompatibility(rows, {ships: 'unknown'}).every(r => !r.ships));
  // Most browsers: every one, or three of the four (Chromium and one other engine).
  const {lacking} = require('./view.js');
  const many = filterCompatibility(rows, {status: 'gaps', ships: 'most'});
  assert(modern.every(r => many.includes(r)));
  assert(many.length > modern.length);
  assert(many.every(r => ['high', 'low'].includes(r.ships) || r.browsers >= 3));
  const safari = find('property', 'text-justify');
  assert.equal(safari.ships, 'limited');
  assert.equal(safari.browsers, 3);
  assert.equal(lacking(safari), 'Safari');
  assert.equal(shipsText(safari).label, 'In 3 of 4 browsers');
  assert(!filterCompatibility(rows, {ships: 'most'}).some(r => r.browsers === 2 && r.ships === 'limited'));
  // Half: at least two of the four, which is almost always Chromium (Chrome and Edge).
  const {shipping} = require('./view.js');
  const halves = filterCompatibility(rows, {status: 'gaps', ships: 'half'});
  assert(many.every(r => halves.includes(r)));
  assert(halves.length > many.length);
  assert(halves.every(r => ['high', 'low'].includes(r.ships) || r.browsers >= 2));
  const chromium = find('property', 'corner-shape');
  assert.equal(chromium.browsers, 2);
  assert.equal(shipping(chromium), 'Chrome and Edge');
  assert.equal(shipsText(chromium).label, 'In 2 of 4 browsers');
  assert(halves.includes(chromium) && !many.includes(chromium));
  assert(!filterCompatibility(rows, {ships: 'half'}).some(r => r.browsers === 1 && r.ships === 'limited'));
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
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@counter-style' && r.name === 'pad').status, 'supported');
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@counter-style' && r.name === 'speak-as').status, 'missing');
  assert.equal(rows.find(r => r.kind === 'descriptor' && r.context === '@font-palette-values' && r.name === 'font-family').status, 'subset');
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
  const {total, modules} = moduleCoverage(rows, {kind: 'property', ships: ''});
  assert.equal(modules.reduce((n, m) => n + m.n, 0), total.n);
  assert.equal(total.n, total.supported + total.differs + total.planned + total.excluded + total.missing);
  // Fully supported properties count as supported, as the ones with a subset do.
  assert.equal(find('property', 'object-fit').status, 'supported');
  const images = modules.find(m => m.module === moduleOf(find('property', 'object-fit')));
  assert(images.supported >= 1);
  const writing = modules.find(m => m.module === 'css-writing-modes');
  assert(writing.missing > 0);
  assert(!modules.some(m => /-\d+$/.test(m.module)));
  const everywhere = moduleCoverage(rows, {kind: 'property'}).total.n;
  const most = moduleCoverage(rows, {kind: 'property', ships: 'most'}).total.n;
  const half = moduleCoverage(rows, {kind: 'property', ships: 'half'}).total.n;
  assert(everywhere > 0 && everywhere < most && most < half && half < total.n);
});

test('vendor-prefixed spellings stay in the inventory but out of coverage and the gap lists', () => {
  const {moduleCoverage} = require('./view.js');
  for (const name of ['-webkit-line-clamp', '-webkit-mask', '@-webkit-keyframes', '-webkit-image-set()']) {
    const row = rows.find(r => r.name === name);
    assert(row, name);
    assert.equal(row.prefixed, true, name);
  }
  assert.equal(find('property', 'line-clamp').prefixed, false);
  assert.equal(find('selector', ':has()').prefixed, false);
  const prefixed = rows.filter(r => r.prefixed && r.kind === 'property').length;
  assert(prefixed > 0);
  assert.equal(moduleCoverage(rows, {kind: 'property', ships: ''}).total.n + prefixed,
    rows.filter(r => r.kind === 'property' && ['supported', 'subset', 'difference', 'planned', 'excluded', 'missing'].includes(r.status)).length);
  assert(!filterCompatibility(rows, {status: 'gaps', unprefixed: true}).some(r => r.prefixed));
  assert(filterCompatibility(rows, {status: 'gaps'}).some(r => r.prefixed));
});
