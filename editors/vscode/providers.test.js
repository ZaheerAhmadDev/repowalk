'use strict'
const test = require('node:test')
const assert = require('node:assert/strict')
const path = require('node:path')
const { inspect } = require('./providers')

test('provider lookup requires a fresh explicit choice and filters results outside the folder', async () => {
  const uri = fsPath => ({ scheme: 'file', fsPath })
  const folder = { name: 'editor', uri: uri(__dirname) }
  const editor = { document: { uri: uri(__filename), version: 4 }, selection: { active: { line: 8, character: 1 } } }
  const calls = []
  const range = { start: { line: 2, character: 1 } }
  const api = {
    workspace: { isTrusted: true },
    window: { activeTextEditor: editor, showQuickPick: () => undefined },
    commands: {
      executeCommand (name) {
        calls.push(name)
        return [
          { uri: uri(path.resolve(__dirname, '../../Cargo.toml')), range },
          { targetUri: uri(path.join(__dirname, 'extension.js')), targetSelectionRange: range }
        ]
      }
    },
    Uri: { file: uri },
    ViewColumn: { Beside: 2 }
  }
  await inspect(api, folder, editor)
  assert.equal(calls.length, 0)
  api.window.showQuickPick = list => {
    if (list[0].kind) return list[2]
    assert.deepEqual(list.map(x => x.label), ['extension.js:3'])
    return list[0]
  }
  api.window.showTextDocument = (target, options) => {
    assert.equal(options.selection, range)
    assert.equal(target.fsPath, path.join(__dirname, 'extension.js'))
  }
  await inspect(api, folder, editor)
  assert.deepEqual(calls, ['vscode.executeImplementationProvider'])
  api.window.showQuickPick = list => { editor.document.version++; return list[0] }
  await assert.rejects(inspect(api, folder, editor), /Reselect/)
  api.workspace.isTrusted = false
  await assert.rejects(inspect(api, folder, editor), /trusted/)
  assert.equal(calls.length, 1)
})
