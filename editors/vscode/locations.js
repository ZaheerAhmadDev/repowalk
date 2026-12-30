'use strict'

const path = require('node:path')
const { realpath, stat } = require('node:fs/promises')

function parse (text) {
  if (Buffer.byteLength(text) > 32768) throw new Error('Trail exceeds 32 KiB.')
  const rows = text.replace(/\r?\n$/, '').split(/\r?\n/)
  if (rows.shift() !== 'RepoWalk trail v1' || !rows.length || rows.length > 32) {
    throw new Error('Copy 1–32 reading locations in RepoWalk Notebook first.')
  }
  return rows.map((row, i) => {
    const [version, start, end, file, ...extra] = row.split('\t')
    if (!file || extra.length || !/^[0-9a-f]{16}$/.test(version) ||
        !/^\d+$/.test(start) || !/^\d+$/.test(end) ||
        Number(end) > 2097152 || Number(start) > Number(end) ||
        /[:\\]/.test(file) || Array.from(file).some(c => /\p{Cc}/u.test(c)) ||
        file.split('/').some(part => ['', '.', '..'].includes(part))) {
      throw new Error('Invalid reading location at row ' + (i + 1))
    }
    return { label: (i + 1) + '. ' + file, file, version, start: Number(start), end: Number(end) }
  })
}

function offsets (text, stop) {
  const bytes = Buffer.from(text)
  if (bytes.length > 2097152 || stop.end > bytes.length) throw new Error('Source size mismatch.')
  // Same non-authenticating change detector as repowalk_core::reader::version.
  let stamp = 0xcbf29ce484222325n
  for (const byte of bytes) stamp = BigInt.asUintN(64, (stamp ^ BigInt(byte)) * 0x100000001b3n)
  if (stamp.toString(16).padStart(16, '0') !== stop.version) throw new Error('Source has changed.')
  return [stop.start, stop.end].map(at => {
    if ((bytes[at] & 0xc0) === 0x80) throw new Error('Invalid UTF-8 boundary.')
    return bytes.toString('utf8', 0, at).length
  })
}

async function open (vscode, folder) {
  const stops = parse(await vscode.env.clipboard.readText())
  const stop = await vscode.window.showQuickPick(stops, { title: 'Choose a RepoWalk location' })
  if (!stop) return
  const root = await realpath(folder.uri.fsPath)
  const file = await realpath(path.join(root, stop.file))
  const relative = path.relative(root, file)
  if (!relative || path.isAbsolute(relative) || relative.split(path.sep)[0] === '..') {
    throw new Error('Location is outside the active workspace.')
  }
  const info = await stat(file)
  if (!info.isFile() || info.size > 2097152) throw new Error('Expected a file up to 2 MiB.')
  const doc = await vscode.workspace.openTextDocument(vscode.Uri.file(file))
  if (doc.isDirty) throw new Error('The target has unsaved changes.')
  const [start, end] = offsets(doc.getText(), stop)
  const selection = new vscode.Range(doc.positionAt(start), doc.positionAt(end))
  await vscode.window.showTextDocument(doc, { selection })
}

module.exports = { parse, offsets, open }
