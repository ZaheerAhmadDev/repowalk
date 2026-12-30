'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const { parse, offsets, open } = require('./locations')

const header = 'RepoWalk trail v1\n'
const row = 'c3e11960f0f3aa41\t13\t18\tsrc/a b.py\n'

test('Notebook bytes map to UTF-16 positions without conflating repeated names', () => {
  const text = '😀 price + price'
  const [first, second] = parse(header + row + row)
  assert.equal(first.file, second.file)
  assert.deepEqual(offsets(text, first), [11, 16])
  assert.throws(() => offsets(text + 'x', first), /changed/)
  assert.throws(() => offsets(text, { ...first, start: 1 }), /boundary/)
})

test('rejects paths outside the workspace and malformed ranges', () => {
  for (const file of ['../x', '/etc/passwd', 'C:/x', 'a\\b', 'a\tb', 'a/./b']) {
    assert.throws(() => parse(header + row.replace('src/a b.py', file)))
  }
  assert.throws(() => parse(header + row.repeat(33)))
  assert.throws(() => parse(header + row.replace('13', '19')))
})

test('opening a stop verifies the target before displaying a selection', async () => {
  const source = '😀 price + price'
  let shown
  const doc = { getText: () => source, positionAt: i => i, isDirty: false }
  const api = {
    env: { clipboard: { readText: () => header + row.replace('src/a b.py', 'locations.test.js') } },
    window: {
      showQuickPick: choices => choices[0],
      showTextDocument: (document, opts) => { shown = opts.selection }
    },
    workspace: { openTextDocument: () => doc },
    Uri: { file: p => p },
    Range: class {
      constructor (start, end) { this.start = start; this.end = end }
    }
  }
  const folder = { uri: { fsPath: __dirname } }
  await open(api, folder)
  assert.deepEqual([shown.start, shown.end], [11, 16])
  doc.isDirty = true
  await assert.rejects(open(api, folder), /unsaved/)
  api.window.showQuickPick = () => undefined
  shown = undefined
  await open(api, folder)
  assert.equal(shown, undefined)
})
