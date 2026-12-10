const FS = require('fs');
const Path = require('path');
const rimraf = require('rimraf');
const childProcess = require('child_process');
const package = require('../package.json');

if (process.env['DONT_COMPILE_NODE_ADDON']?.split(',').includes(package.name)) {
  return;
}

const projectRoot = Path.join(__dirname, '..');
const outputFile = Path.join(projectRoot, 'index.node');
const targetFolder = Path.join(projectRoot, 'target');

rimraf.sync(outputFile);
rimraf.sync(targetFolder);

// nodejs-mobile sets CARGO_BUILD_TARGET when it builds native modules for
// Android. nj-cli names the library it copies after the host OS (e.g. .dylib on
// macOS), so build with cargo directly and copy the Android .so ourselves.
const cargoTarget = process.env['CARGO_BUILD_TARGET'];
if (cargoTarget?.includes('android')) {
  const cargoBuild = childProcess.spawnSync(
    'cargo',
    ['build', '--release', '--target', cargoTarget],
    {cwd: projectRoot, stdio: 'inherit'},
  );
  if (cargoBuild.status !== 0) {
    process.exit(cargoBuild.status ?? 1);
  }
  const cargoToml = FS.readFileSync(Path.join(projectRoot, 'Cargo.toml'), 'utf8');
  const crateName = /^name\s*=\s*"([^"]+)"/m.exec(cargoToml)[1];
  const libName = `lib${crateName.replace(/-/g, '_')}.so`;
  FS.copyFileSync(
    Path.join(targetFolder, cargoTarget, 'release', libName),
    outputFile,
  );
  return;
}

const njCliBuild = childProcess.spawnSync(
  'nj-cli',
  ['build', '--release', '--out=.'],
  {stdio: 'inherit'},
);
if (njCliBuild.status !== 0) {
  process.exit(njCliBuild.status);
}
