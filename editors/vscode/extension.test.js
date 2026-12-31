'use strict'

const assert = require('node:assert/strict')
const { EventEmitter } = require('node:events')
const fs = require('node:fs')
const path = require('node:path')
const vm = require('node:vm')
const test = require('node:test')

test('trusted local files preserve positions and reject unsafe requests', async () => {
  const root = path.resolve('demo project')
  const calls = []
  const commands = {}
  const errors = []
  const uri = { scheme: 'file', fsPath: path.join(root, 'src', 'one file.py') }
  const document = {
    uri,
    version: 1,
    getText: () => 'price',
    lineAt: () => ({ text: '😀 price + price' })
  }
  const editor = { document, selection: { start: { line: 4, character: 11 }, active: { line: 4 } } }
  const api = {
    env: {},
    ViewColumn: { Beside: 2 },
    window: {
      activeTextEditor: editor,
      showErrorMessage: msg => errors.push(msg),
      showTextDocument: () => {}
    },
    workspace: {
      isTrusted: true,
      getWorkspaceFolder: () => ({ uri: { scheme: 'file', fsPath: root } }),
      getConfiguration: () => ({ get: () => path.resolve('bin', 'repowalk') }),
      openTextDocument: () => {}
    },
    commands: { registerCommand: (name, handler) => { commands[name] = handler } }
  }
  const mocks = {
    vscode: api,
    'node:fs/promises': { realpath: async value => value },
    'node:child_process': {
      spawn (exe, args) {
        calls.push(Array.from(args))
        const child = new EventEmitter()
        child.unref = () => {}
        queueMicrotask(() => child.emit('spawn'))
        return child
      },
      execFile (exe, args, options, cb) {
        calls.push(Array.from(args))
        cb(null, { stdout: 'ok' })
      }
    }
  }
  const extension = {}
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, 'extension.js'), 'utf8'), {
    require: name => mocks[name] || require(name), exports: extension
  })
  extension.activate({ subscriptions: [] })
  for (const key of ['open', 'explain', 'flow', 'review', 'trace']) {
    await commands['repowalk.' + key]()
  }
  assert.deepEqual(calls, [
    [root, '--code', 'src/one file.py:5'],
    ['explain', 'price', root],
    ['flow', '--from', 'price', '--md', root],
    ['review', root],
    ['trace-value', 'price', '--at=src/one file.py:5', '--column', '11', root]
  ])
  editor.selection.end = { line: 5, character: 3 }
  await commands['repowalk.selection']()
  assert.deepEqual(calls.pop(), ['explain-selection', '--at=src/one file.py:5', '--column', '11', '--end', '6:3', root])
  editor.selection.isEmpty = true
  await commands['repowalk.selection']()
  assert.match(errors.pop(), /Select code/)
  editor.selection.isEmpty = false
  document.isDirty = true
  await commands['repowalk.trace']()
  assert.match(errors.pop(), /Save/)
  document.isDirty = false
  uri.fsPath = path.resolve('outside.py')
  await commands['repowalk.open']()
  assert.match(errors.pop(), /outside/)
  api.workspace.isTrusted = false
  await commands['repowalk.review']()
  assert.match(errors.pop(), /trusted/)
  assert.equal(calls.length, 5)
})
