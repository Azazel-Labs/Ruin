// The SDK's own page compiler, run without the build tool that usually runs it (hvigor, which is Huawei's and closed).
//
// Two things differ from how the SDK has it. The compiler asks the build tool where source maps go; here nothing does,
// so it gets an answer that nothing uses. And outside the build tool it turns imports into the names that the system
// loads with patterns, which trip over types and packages, so they're done here from the parsed file.
const fs = require('fs');
const path = require('path');
const loader = process.env.ETS_LOADER;
const inLoader = (file) => require(path.join(loader, file));
const ts = inLoader('node_modules/typescript');

const { SourceMapGenerator } = inLoader('lib/fast_build/ark_compiler/generate_sourcemap.js');
const quiet = { debug() {}, info() {}, warn: console.warn, error: console.error };
SourceMapGenerator.rollupObject = {
  share: {
    arkProjectConfig: {},
    projectConfig: { cachePath: process.env.cachePath, aceModuleBuild: process.env.aceModuleBuild, buildMode: 'Debug' },
    getLogger: () => quiet,
  },
};

const { projectConfig } = inLoader('main.js');
projectConfig.buildMode = 'Debug';
const root = process.env.aceModuleRoot;

/** What a file of ours is called once it's compiled: @bundle:dev.ruin.market/entry/ets/entryability/EntryAbility. */
function ours(from, specifier) {
  const at = path.relative(root, path.resolve(path.dirname(from), specifier)).split(path.sep).join('/');
  return `@bundle:${projectConfig.bundleName}/${projectConfig.moduleName}/ets/${at.replace(/\.(ets|ts)$/, '')}`;
}
const system = (name) => name.replace(/\.d\.e?ts$/, '').replace(/^@(ohos|hms|system|arkts)\./, '@$1:');

/** `import { window } from "@kit.ArkUI"` is `import window from "@ohos:window"`: the SDK has a list for each kit. */
function kit(specifier, clause) {
  const { symbols } = inLoader(`kit_configs/${specifier}.json`);
  if (!clause?.namedBindings || !ts.isNamedImports(clause.namedBindings)) {
    throw new Error(`${specifier}: name what's imported from a kit`);
  }
  return clause.namedBindings.elements.filter((e) => !e.isTypeOnly).map((e) => {
    const { source, bindings } = symbols[(e.propertyName ?? e.name).text];
    const name = e.name.text;
    const what = bindings === 'default' ? name : `{ ${bindings === name ? name : `${bindings} as ${name}`} }`;
    return `import ${what} from "${system(source)}";`;
  }).join('\n');
}

/** A type that's handed on, `export { Rect } from "./Rect"`, has nothing to hand on once it's compiled. */
function values(file, statement) {
  const program = inLoader('lib/ets_checker.js').languageService.getProgram();
  const original = program.getSourceFile(file.split(path.sep).join('/'));
  const checker = program.getTypeChecker();
  const types = new Set();
  for (const handed of original.statements.filter((s) => ts.isExportDeclaration(s) && s.exportClause?.elements)) {
    for (const element of handed.exportClause.elements) {
      let symbol = checker.getSymbolAtLocation(element.name);
      if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = checker.getAliasedSymbol(symbol);
      if (symbol && !(symbol.flags & ts.SymbolFlags.Value)) types.add(element.name.text);
    }
  }
  return statement.exportClause.elements.filter((e) => !types.has(e.name.text)).map((e) => e.getText()).join(', ');
}

inLoader('lib/ark_utils.js').transformModuleSpecifier = (file, text) => {
  const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  let out = '', done = 0;
  for (const statement of source.statements) {
    const specifier = statement.moduleSpecifier;
    if (!specifier) continue;
    const name = specifier.text, from = statement.getStart(source);
    let line;
    if (statement.importClause?.isTypeOnly || (ts.isExportDeclaration(statement) && statement.isTypeOnly)) {
      line = '';
    } else if (name.startsWith('@kit.')) {
      line = kit(name, statement.importClause);
    } else {
      const handed = ts.isExportDeclaration(statement) && statement.exportClause?.elements;
      const start = handed ? `export { ${values(file, statement)} } from ` : text.slice(from, specifier.getStart(source));
      const to = name.startsWith('.') ? ours(file, name) : system(name);
      line = start + JSON.stringify(to) + ';';
    }
    out += text.slice(done, from) + line;
    done = statement.end;
  }
  // `import(library)`, whose name is only known as the app runs, is always one of the app's own libraries.
  const rest = text.slice(done).replace(/\bimport\((\w+)\)/g,
    `import("@app:${projectConfig.bundleName}/${projectConfig.moduleName}/" + $1)`);
  return out + rest;
};
const checks = inLoader('lib/validate_ui_syntax.js');
const processSystemApi = checks.processSystemApi;
checks.processSystemApi = (text, temporary, ...rest) => (temporary ? text : processSystemApi(text, temporary, ...rest));

// The settings for modules are older than those beside them: they lack the components of the last few years.
const settings = (file) => ts.readConfigFile(path.join(loader, file), ts.sys.readFile).config;
const modules = settings('tsconfig.esm.json');
modules.compilerOptions.ets = settings('tsconfig.json').compilerOptions.ets;
// TypeScript refuses settings that name no file. Webpack hands it the real ones.
modules.files = ['none.ts'];
fs.writeFileSync(path.join(process.env.cachePath, 'none.ts'), '');
const configFile = path.join(process.env.cachePath, 'tsconfig.json');
fs.writeFileSync(configFile, JSON.stringify(modules));

module.exports = (env, argv) => {
  const config = inLoader('webpack.config.js')(env, argv);
  const uses = config.module.rules.flatMap((rule) => rule.use ?? []);
  uses.find((use) => use.loader === 'ts-loader').options.configFile = configFile;
  return config;
};
