'use strict'

const vscode = require('vscode')
const path = require('node:path')
const { realpath } = require('node:fs/promises')
const { execFile, spawn } = require('node:child_process')
const run = require('node:util').promisify(execFile)

async function invoke (command) {
  const editor = vscode.window.activeTextEditor
  const doc = editor?.document
  const folder = doc && vscode.workspace.getWorkspaceFolder(doc.uri)
  if (!vscode.workspace.isTrusted || !folder || doc.uri.scheme !== 'file' ||
      folder.uri.scheme !== 'file' || vscode.env.remoteName) {
    throw new Error('Open a file in a trusted local workspace.')
  }
  if (command === 'repowalk.location') return require('./locations').open(vscode, folder)
  if (doc.isDirty) throw new Error('Save the current file before inspecting disk contents.')
  if (command === 'repowalk.provider') return require('./providers').inspect(vscode, folder, editor)
  const selection = editor.selection
  const range = command !== 'repowalk.selection' && (selection.isEmpty ? doc.getWordRangeAtPosition(selection.active) : selection)
  const symbol = range && doc.getText(range)
  const version = doc.version
  const gui = command === 'repowalk.open'
  const exe = vscode.workspace.getConfiguration('repowalk').get(gui ? 'gui' : 'cli')
  if (!exe || !path.isAbsolute(exe)) throw new Error('Configure the absolute RepoWalk executable path in user settings.')
  const root = await realpath(folder.uri.fsPath)
  const relative = path.relative(root, await realpath(doc.uri.fsPath))
  if (!relative || path.isAbsolute(relative) || relative.split(path.sep)[0] === '..') {
    throw new Error('The file resolves outside the workspace.')
  }
  if (doc.isDirty || doc.version !== version) throw new Error('The document changed. Select the value again.')
  if (gui) {
    const source = relative.split(path.sep).join('/') + ':' + (selection.active.line + 1)
    await new Promise((resolve, reject) => {
      const child = spawn(exe, [root, '--code', source], { cwd: root, stdio: 'ignore', detached: true })
      child.once('error', reject)
      child.once('spawn', () => { child.unref(); resolve() })
    })
    return
  }
  let args = ['review', root]
  if (command === 'repowalk.selection') {
    if (selection.isEmpty) throw new Error('Select code in one function to explain.')
    const column = pos => Array.from(doc.lineAt(pos.line).text.slice(0, pos.character)).length + 1
    const source = relative.split(path.sep).join('/') + ':' + (selection.start.line + 1)
    const end = (selection.end.line + 1) + ':' + column(selection.end)
    args = ['explain-selection', '--at=' + source, '--column', String(column(selection.start)), '--end', end, root]
  } else if (command !== 'repowalk.review') {
    if (!symbol || !/^[\p{L}_$][\p{L}\p{N}_$]{0,199}$/u.test(symbol)) {
      throw new Error('Select a single identifier or place the cursor on one.')
    }
    if (command === 'repowalk.trace') {
      // VS Code columns count UTF-16 units. The CLI counts Unicode scalar values.
      const { line, character } = range.start
      const prefix = doc.lineAt(line).text.slice(0, character)
      const column = Array.from(prefix).length + 1
      const source = relative.split(path.sep).join('/') + ':' + (line + 1)
      args = ['trace-value', symbol, '--at=' + source, '--column', String(column), root]
    } else if (command === 'repowalk.flow') {
      args = ['flow', '--from', symbol, '--md', root]
    } else {
      args = ['explain', symbol, root]
    }
  }
  const { stdout } = await run(exe, args, { cwd: root, timeout: 60000, maxBuffer: 4194304 })
  if (doc.isDirty || doc.version !== version) throw new Error('The document changed. Run the command again.')
  const report = await vscode.workspace.openTextDocument({ content: stdout, language: 'plaintext' })
  await vscode.window.showTextDocument(report, vscode.ViewColumn.Beside)
}

exports.activate = function (context) {
  for (const { command } of require('./package.json').contributes.commands) {
    context.subscriptions.push(vscode.commands.registerCommand(command, () =>
      invoke(command).catch(error => vscode.window.showErrorMessage('RepoWalk: ' + error.message))))
  }
}
