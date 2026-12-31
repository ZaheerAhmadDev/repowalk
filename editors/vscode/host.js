'use strict'

// Run only in a disposable extension host with the documented sample.ts.
const assert = require('node:assert/strict')
const vscode = require('vscode')
const { inspect } = require('./providers')

exports.run = async function () {
  const [folder] = vscode.workspace.workspaceFolders
  const uri = vscode.Uri.joinPath(folder.uri, 'sample.ts')
  const editor = await vscode.window.showTextDocument(uri)
  assert.equal(editor.document.lineAt(3).text, 'const output = twice(21)')
  editor.selection = new vscode.Selection(3, 16, 3, 16)
  assert.ok(vscode.workspace.isTrusted)
  assert.equal(vscode.window.activeTextEditor, editor)
  await vscode.extensions.getExtension('vscode.typescript-language-features')?.activate()
  // Automate only the two picker decisions. Resolve and open actual provider results.
  const window = Object.create(vscode.window, {
    showQuickPick: { value: async items => {
      const item = items.find(i => i.label === 'Definitions' || i.label === 'sample.ts:1')
      assert.ok(item)
      return item
    } }
  })
  const target = await inspect({ window, workspace: vscode.workspace, commands: vscode.commands,
    Uri: vscode.Uri, ViewColumn: vscode.ViewColumn }, folder, editor)
  assert.equal(target.document.uri.fsPath, uri.fsPath)
  assert.equal(target.selection.start.line, 0)
  target.selection = new vscode.Selection(1, 9, 1, 14)
  await vscode.commands.executeCommand('repowalk.selection')
  const report = vscode.window.activeTextEditor.document
  assert.ok(report.isUntitled)
  assert.match(report.getText(), /sample\.ts/)
  console.log('RepoWalk live definition and selection passed')
}
