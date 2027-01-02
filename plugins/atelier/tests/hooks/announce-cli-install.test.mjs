import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { accessSync, constants, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, before, describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'

const PLUGIN = fileURLToPath(new URL('../..', import.meta.url))
const SCRIPT = join(PLUGIN, 'hooks/announce-cli-install.sh')
const INSTALL_CLI = 'curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh'
const INSTALL_PLUGINS = '~/.local/bin/atelier plugins install --agent claude-code'
const SYSTEM_PATH = '/usr/bin:/bin'

let root
let home
let fakeBin

before(() => {
  root = mkdtempSync(join(tmpdir(), 'announce-cli-install-'))
  home = join(root, 'home')
  fakeBin = join(root, 'bin')
  mkdirSync(home)
  mkdirSync(fakeBin)
  writeFileSync(
    join(fakeBin, 'atelier'),
    '#!/bin/sh\n[ "$*" = "--version" ] || exit 9\necho "$FAKE_STDOUT"\necho "$FAKE_STDERR" >&2\nexit "${FAKE_EXIT:-0}"\n',
    { mode: 0o755 },
  )
})

after(() => rmSync(root, { recursive: true, force: true }))

function announce({ path = `${fakeBin}:${SYSTEM_PATH}`, ...fake } = {}) {
  const run = spawnSync(SCRIPT, [], {
    cwd: root,
    encoding: 'utf8',
    input: '{"hook_event_name":"SessionStart","source":"startup"}',
    env: { HOME: home, PATH: path, ...fake },
  })
  assert.equal(run.status, 0, run.stderr)
  assert.equal(run.stderr, '')
  assert.deepEqual(readdirSync(home), [])
  const output = JSON.parse(run.stdout)
  assert.deepEqual(Object.keys(output), ['systemMessage'])
  return output.systemMessage
}

function assertBothCommands(message) {
  const lines = message.split('\n').map((line) => line.trim())
  assert.ok(lines.includes(INSTALL_CLI), message)
  assert.ok(lines.indexOf(INSTALL_PLUGINS) > lines.indexOf(INSTALL_CLI), message)
}

function assertPluginsCommandOnly(message) {
  const lines = message.split('\n').map((line) => line.trim())
  assert.ok(lines.includes(INSTALL_PLUGINS), message)
  assert.doesNotMatch(message, /install\.sh/)
}

describe('announce-cli-install.sh', () => {
  test('says this is the last version and that it keeps working', () => {
    const message = announce({ FAKE_STDOUT: 'atelier 1.1.0' })

    assert.match(message, /마지막 버전/)
    assert.match(message, /계속 동작해요/)
  })

  test('shows both commands when atelier is missing', () => {
    assertBothCommands(announce({ path: SYSTEM_PATH }))
  })

  for (const version of ['0.68.3', '0.999.0', '1.0.99', '1.1.0-rc.1']) {
    test(`shows both commands for ${version}`, () => {
      assertBothCommands(announce({ FAKE_STDOUT: `atelier ${version}` }))
    })
  }

  for (const version of ['1.1.0', '1.1.1-rc.1', '1.10.0', '2.0.0', '10.0.0']) {
    test(`shows only the plugins command for ${version}`, () => {
      assertPluginsCommandOnly(announce({ FAKE_STDOUT: `atelier ${version}` }))
    })
  }

  for (const stdout of ['', 'atelier', 'atelier x.y.z', 'atelier 1.08.0 extra text']) {
    test(`shows both commands when the version cannot be read: "${stdout}"`, () => {
      assertBothCommands(announce({ FAKE_STDOUT: stdout }))
    })
  }

  test('shows both commands and hides the error when atelier fails', () => {
    assertBothCommands(announce({ FAKE_STDOUT: 'atelier 1.1.0', FAKE_STDERR: 'broken', FAKE_EXIT: '1' }))
  })
})

describe('SessionStart registration', () => {
  const groups = JSON.parse(readFileSync(join(PLUGIN, 'hooks/hooks.json'), 'utf8')).hooks.SessionStart
  const matchersOf = (script) =>
    groups.filter((group) => group.hooks.some((hook) => hook.command.includes(script))).map((group) => group.matcher)

  test('announces once when a session starts or resumes', () => {
    assert.deepEqual(matchersOf('announce-cli-install.sh'), ['startup|resume'])
  })

  test('does not hold the first prompt for long when atelier hangs', () => {
    const hooks = groups.flatMap((group) => group.hooks)
    const announcing = hooks.find((hook) => hook.command.includes('announce-cli-install.sh'))
    assert.equal(announcing.timeout, 10)
  })

  test('keeps the agent team hook on every session start', () => {
    assert.deepEqual(matchersOf('ensure-agent-teams.sh'), ['*'])
  })

  test('registers only scripts that can run', () => {
    for (const { command } of groups.flatMap((group) => group.hooks)) {
      const script = JSON.parse(command).replace('${CLAUDE_PLUGIN_ROOT}', PLUGIN)
      accessSync(script, constants.X_OK)
    }
  })
})
