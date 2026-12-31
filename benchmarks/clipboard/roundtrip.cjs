'use strict'

// Only use disposable hosted runners. Never read or restore a personal clipboard.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { parse, offsets } = require('../../editors/vscode/locations')

function roundtrip (payload) {
  assert.equal(process.env.GITHUB_ACTIONS, 'true')
  assert.equal(process.env.CLIPBOARD_RUNNER, 'github-hosted')
  const options = { encoding: 'utf8', timeout: 15000, maxBuffer: 65536 }
  switch (process.platform) {
    case 'darwin': {
      const env = { ...process.env, LC_ALL: 'en_US.UTF-8' }
      execFileSync('pbcopy', [], { ...options, env, input: payload })
      return execFileSync('pbpaste', [], { ...options, env })
    }
    case 'win32': {
      const script = [
        "$ErrorActionPreference = 'Stop'",
        'Add-Type -AssemblyName System.Windows.Forms',
        '$bytes = [Convert]::FromBase64String($env:TRAIL_BASE64)',
        '[Windows.Forms.Clipboard]::SetText([Text.Encoding]::UTF8.GetString($bytes))',
        '$text = [Windows.Forms.Clipboard]::GetText()',
        '[Console]::Write([Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($text)))'
      ].join('\n')
      const env = { ...process.env, TRAIL_BASE64: Buffer.from(payload).toString('base64') }
      const result = execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-STA', '-Command', script], { ...options, env })
      return Buffer.from(result, 'base64').toString('utf8')
    }
    case 'linux': {
      const args = ['-selection', 'clipboard', '-target', 'UTF8_STRING']
      // The background X11 owner exits after the paste. Do not inherit output pipes.
      execFileSync('xclip', [...args, '-in', '-loops', '1'], {
        ...options, input: payload, stdio: ['pipe', 'ignore', 'ignore']
      })
      return execFileSync('xclip', [...args, '-out'], options)
    }
    default:
      throw new Error('Unsupported clipboard platform')
  }
}

function verify (transfer) {
  const source = '😀 price + price'
  const file = 'src/café 价格.py'
  const header = 'RepoWalk trail v1'
  const rows = ['13\t18', '5\t10'].map(range => 'c3e11960f0f3aa41\t' + range + '\t' + file)
  for (const eol of ['\n', '\r\n']) {
    const payload = [header, ...rows, ''].join(eol)
    const pasted = transfer(payload)
    assert.ok(pasted.replace(/\r\n/g, '\n') === payload.replace(/\r\n/g, '\n'), 'Trail text changed')
    const stops = parse(pasted)
    assert.deepEqual(stops.map(stop => stop.file), [file, file])
    assert.deepEqual(stops.map(stop => offsets(source, stop)), [[11, 16], [3, 8]])
    assert.throws(() => offsets(source + '!', stops[0]), /changed/)
    assert.throws(() => offsets(source, { ...stops[0], start: 1 }), /boundary/)
  }
}

if (require.main === module) {
  verify(roundtrip)
  console.log(process.platform, 'native clipboard passed LF and CRLF, Unicode paths, ordered repeated selections, stale source and invalid boundaries')
}

module.exports = { verify }
