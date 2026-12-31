'use strict'

const { realpath, stat } = require('node:fs/promises')
const path = require('node:path')

const providers = [
  ['Definitions', 'Definition'],
  ['Type definitions', 'TypeDefinition'],
  ['Implementations', 'Implementation'],
  ['References', 'Reference'],
  ['Call signatures and overloads', 'SignatureHelp']
]

async function local (root, uri) {
  if (!uri || uri.scheme !== 'file' || uri.authority || uri.query || uri.fragment) return
  const target = await realpath(uri.fsPath)
  const relative = path.relative(root, target)
  if (!relative || path.isAbsolute(relative) || relative.split(path.sep)[0] === '..') return
  const info = await stat(target)
  if (info.isFile() && info.size <= 2097152) return { relative, target }
}

async function inspect (vscode, folder, editor) {
  const { document: doc } = editor
  const position = editor.selection.active
  const version = doc.version
  const root = await realpath(folder.uri.fsPath)
  const check = () => {
    if (!vscode.workspace.isTrusted || doc.isDirty || doc.version !== version ||
        vscode.window.activeTextEditor !== editor) throw new Error('Reselect a saved location in the trusted project.')
  }
  check()
  if (!(await local(root, doc.uri))) throw new Error('Select a local project file up to 2 MiB.')
  const choice = await vscode.window.showQuickPick(providers.map(([label, kind]) => ({ label, kind })), {
    title: 'Use installed language providers for ' + folder.name + ' once',
    placeHolder: 'Choose only if you trust their source and network access.'
  })
  if (!choice) return
  check()
  const result = await vscode.commands.executeCommand('vscode.execute' + choice.kind + 'Provider', doc.uri, position)
  check()
  if (choice.kind === 'SignatureHelp' && result?.signatures?.length) {
    const content = result.signatures.slice(0, 25).map((s, i) =>
      (i === result.activeSignature ? 'Suggested · ' : '') + s.label.slice(0, 500)).join('\n')
    const report = await vscode.workspace.openTextDocument({ content, language: 'plaintext' })
    return vscode.window.showTextDocument(report, vscode.ViewColumn.Beside)
  }
  const items = []
  for (const row of Array.isArray(result) ? result.slice(0, 100) : []) {
    const uri = row.targetUri || row.uri
    const range = row.targetSelectionRange || row.targetRange || row.range
    const file = await local(root, uri).catch(() => null)
    if (!file || !range?.start) continue
    items.push({ label: file.relative + ':' + (range.start.line + 1), uri, range, target: file.target })
  }
  if (!items.length) throw new Error('No project result from the provider. Try Explain Symbol and Calls or Explain Selected Code.')
  const item = await vscode.window.showQuickPick(items, { title: choice.label + ' · first 100 provider results checked' })
  if (!item) return
  check()
  if ((await local(root, item.uri))?.target !== item.target) throw new Error('Target changed. Run the lookup again.')
  return vscode.window.showTextDocument(vscode.Uri.file(item.target), { selection: item.range, viewColumn: vscode.ViewColumn.Beside })
}

module.exports = { inspect }
