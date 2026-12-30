'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const { parse, offsets } = require('./locations')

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
