'use strict'

// Only run in the workflow's disposable profile with the generated fixture.
const assert = require('node:assert/strict')
const vscode = require('vscode')

exports.run = async function () {
  assert.equal(process.env.PRIVATE_DISPLAY, 'github-hosted')
  const [folder] = vscode.workspace.workspaceFolders
  const uri = vscode.Uri.joinPath(folder.uri, 'sample.ts')
  const source = await vscode.window.showTextDocument(uri)
  assert.equal(source.document.lineAt(3).text, 'const output = twice(21)')
  source.selection = new vscode.Selection(0, 0, 0, 0)
  const payload = await vscode.env.clipboard.readText()
  assert.ok(payload === 'RepoWalk trail v1\nb2b1759e6bdbf06c\t60\t65\tsample.ts\n')
  assert.ok(vscode.workspace.isTrusted)
  const extension = vscode.extensions.all.find(item => item.packageJSON.name === 'repowalk-local')
  assert.ok(extension)
  await extension.activate()
  const command = vscode.commands.executeCommand('repowalk.location')
  await new Promise(resolve => setTimeout(resolve, 1500))
  await vscode.commands.executeCommand('workbench.action.acceptSelectedQuickOpenItem')
  await command
  const editor = vscode.window.activeTextEditor
  assert.equal(editor.document.uri.fsPath, uri.fsPath)
  assert.equal(editor.selection.start.line, 3)
  assert.equal(editor.selection.start.character, 15)
  assert.equal(editor.selection.end.character, 20)
  assert.equal(editor.document.getText(editor.selection), 'twice')
  console.log('Verified Notebook to VS Code selection on line 4')
}
