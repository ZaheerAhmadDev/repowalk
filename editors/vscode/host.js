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
      const item = items.find(i => i.label === 'Definitions' || i.label === 'sample.ts:1' || i.label === '1. sample.ts')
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
  // Keep the system clipboard untouched. This is the exact LF fixture in the guide.
  const trail = 'RepoWalk trail v1\nb2b1759e6bdbf06c\t60\t65\tsample.ts'
  await require('./locations').open({ window, workspace: vscode.workspace, Uri: vscode.Uri,
    Range: vscode.Range, env: { clipboard: { readText: async () => trail } } }, folder)
  const returned = vscode.window.activeTextEditor
  assert.equal(returned.document.uri.fsPath, uri.fsPath)
  assert.equal(returned.selection.start.line, 3)
  assert.equal(returned.document.getText(returned.selection), 'twice')
  console.log('RepoWalk live definition and selection passed')
}
