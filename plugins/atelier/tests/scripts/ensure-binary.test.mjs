import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, sep } from 'node:path'
import { afterEach, beforeEach, describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'

const PLUGIN_SRC = fileURLToPath(new URL('../..', import.meta.url))
const PLUGIN_VERSION = JSON.parse(readFileSync(join(PLUGIN_SRC, '.claude-plugin/plugin.json'), 'utf8')).version
const HIGHER = '999.0.0'
const LOWER = '0.0.1'
const SYSTEM_PATH = '/usr/bin:/bin'

let root
let home
let fakeBin
let installDir
let installed
let script
let built

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), 'ensure-binary-')))
  home = join(root, 'home')
  fakeBin = join(root, 'fake-bin')
  installDir = join(home, '.local/bin')
  installed = join(installDir, 'atelier')
  const plugin = join(root, 'plugin')
  script = join(plugin, 'scripts/ensure-binary.sh')
  built = join(plugin, 'cli/target/release/atelier')

  for (const file of ['scripts/ensure-binary.sh', '.claude-plugin/plugin.json']) {
    mkdirSync(dirname(join(plugin, file)), { recursive: true })
    copyFileSync(join(PLUGIN_SRC, file), join(plugin, file))
  }
  mkdirSync(home)
  mkdirSync(fakeBin)
  cargoBuilds(versionScript(PLUGIN_VERSION))
})

afterEach(() => rmSync(root, { recursive: true, force: true }))

function versionScript(version) {
  return `#!/bin/sh\necho "atelier ${version}"\n`
}

function executable(file, body) {
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, body)
  chmodSync(file, 0o755)
}

function cargoBuilds(binary) {
  const template = join(root, 'built-template')
  executable(template, binary)
  executable(
    join(fakeBin, 'cargo'),
    `#!/bin/sh
out="$(dirname "$4")/target/release"
mkdir -p "$out" && cp "${template}" "$out/atelier"
`,
  )
}

function failingCommand(name, body = '') {
  executable(join(fakeBin, name), `#!/bin/sh\n${body}\nexit 1\n`)
}

function ensureBinary() {
  assert.ok(realpathSync(home).startsWith(realpathSync(tmpdir()) + sep), `HOME is not temporary: ${home}`)
  const run = spawnSync('/bin/bash', [script], {
    cwd: root,
    encoding: 'utf8',
    env: { HOME: home, PATH: `${fakeBin}:${SYSTEM_PATH}` },
  })
  return { code: run.status, output: `${run.stdout}${run.stderr}` }
}

function installedVersion() {
  const run = spawnSync(installed, ['--version'], { encoding: 'utf8', env: { HOME: home, PATH: SYSTEM_PATH } })
  return run.stdout?.trim().split(' ').at(-1) ?? 'missing'
}

describe('ensure-binary.sh with the install directory missing from PATH', () => {
  test('keeps a higher installed version', () => {
    executable(installed, versionScript(HIGHER))

    const r = ensureBinary()

    assert.equal(r.code, 0, r.output)
    assert.equal(installedVersion(), HIGHER)
  })

  test('does not build when the installed version matches', () => {
    executable(installed, versionScript(PLUGIN_VERSION))

    const r = ensureBinary()

    assert.equal(r.code, 0, r.output)
    assert.equal(existsSync(built), false)
  })

  test('updates a lower installed version', () => {
    executable(installed, versionScript(LOWER))

    const r = ensureBinary()

    assert.equal(r.code, 0, r.output)
    assert.match(r.output, /updated successfully/)
    assert.equal(installedVersion(), PLUGIN_VERSION)
    assert.deepEqual(readdirSync(installDir), ['atelier'])
  })

  test('installs when nothing is installed', () => {
    const r = ensureBinary()

    assert.equal(r.code, 0, r.output)
    assert.match(r.output, /installed successfully/)
    assert.equal(installedVersion(), PLUGIN_VERSION)
    assert.deepEqual(readdirSync(installDir), ['atelier'])
  })

  test('installs when atelier exists only in another PATH directory', () => {
    executable(join(fakeBin, 'atelier'), versionScript(HIGHER))

    const r = ensureBinary()

    assert.equal(r.code, 0, r.output)
    assert.equal(installedVersion(), PLUGIN_VERSION)
  })
})

describe('ensure-binary.sh when the replacement fails', () => {
  beforeEach(() => executable(installed, versionScript(LOWER)))

  function assertOldBinaryOnly(r) {
    assert.notEqual(r.code, 0, r.output)
    assert.equal(installedVersion(), LOWER)
    assert.deepEqual(readdirSync(installDir), ['atelier'])
  }

  test('keeps the old binary when copying fails partway', () => {
    failingCommand('cp', 'echo partial > "$2"')
    executable(built, versionScript(PLUGIN_VERSION))
    executable(join(fakeBin, 'cargo'), '#!/bin/sh\nexit 0\n')

    assertOldBinaryOnly(ensureBinary())
  })

  test('keeps the old binary when the new one does not run', () => {
    cargoBuilds('#!/bin/sh\nexit 1\n')

    assertOldBinaryOnly(ensureBinary())
  })

  test('keeps the old binary when moving into place fails', () => {
    failingCommand('mv')

    assertOldBinaryOnly(ensureBinary())
  })

  test('rejects a built binary whose version differs from plugin.json', () => {
    cargoBuilds(versionScript(HIGHER))

    assertOldBinaryOnly(ensureBinary())
  })
})
