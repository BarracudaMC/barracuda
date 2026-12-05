/*
 * Barracuda LuaMC VS Code Extension
 */

import * as vscode from 'vscode';
import {
  LanguageClient,
  LanguageClientOptions,
  TransportKind,
  StreamInfo,
} from 'vscode-languageclient/node';

let client: LanguageClient | undefined;

export function activate(context: vscode.ExtensionContext): void {
  const serverModule = context.asAbsolutePath(
    path.join('dist', 'server.js')
  );

  const debugOptions = { execArgv: ['--nolazy', '--inspect=6009'] };

  const serverOptions: any = {
    run: { module: serverModule, transport: TransportKind.ipc },
    debug: { module: serverModule, transport: TransportKind.ipc, options: debugOptions },
  };

  const clientOptions: any = {
    documentSelector: [{ scheme: 'file', language: 'luamc' }],
    synchronize: {
      configurationSection: 'luamc',
    },
  };

  client = new LanguageClient(
    'barracuda-luamc',
    'Barracuda LuaMC',
    serverOptions,
    clientOptions
  );

  client.start();
}

export function deactivate(): Thenable<void> | undefined {
  if (!client) return undefined;
  return client.stop();
}

import * as path from 'path';