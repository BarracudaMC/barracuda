/*
 * Barracuda LuaMC Language Server
 * Provides completion, hover, and diagnostics for .luamc scripts
 * based on the generated event schema.
 */

import {
  createConnection,
  ProposedFeatures,
  TextDocuments,
  CompletionParams,
  CompletionItem,
  CompletionItemKind,
  Hover,
  HoverParams,
  TextDocumentPositionParams,
  Diagnostic,
  DiagnosticSeverity,
  InitializeParams,
  InitializeResult,
  TextDocumentSyncKind,
} from 'vscode-languageserver/node';
import { TextDocument } from 'vscode-languageserver-textdocument';
import * as fs from 'fs';
import * as path from 'path';

// Connection over stdio (VS Code launches server via stdin/stdout)
const connection = createConnection(ProposedFeatures.all);
const documents = new TextDocuments(TextDocument);

let schema: any = { events: {}, api: {} };

// Load schema
function loadSchema() {
  try {
    const schemaPath = path.join(__dirname, '..', '..', '..', '.barracuda', 'schema', 'events.json');
    if (fs.existsSync(schemaPath)) {
      schema = JSON.parse(fs.readFileSync(schemaPath, 'utf-8'));
      connection.console.log('Loaded Barracuda event schema');
    }
  } catch (e) {
    connection.console.warn('Could not load schema: ' + e);
  }
}

loadSchema();

// Initialize
connection.onInitialize((params: InitializeParams): InitializeResult => {
  return {
    capabilities: {
      textDocumentSync: TextDocumentSyncKind.Incremental,
      completionProvider: { resolveProvider: false },
      hoverProvider: true,
    },
  };
});

// Diagnostics on change
documents.onDidChangeContent((change: any) => {
  const diagnostics: Diagnostic[] = [];
  const doc = change.document;
  const text = doc.getText();

  // Simple check: unknown event names in Barracuda.on("...")
  const eventRegex = /Barracuda\.on\("([^"]+)"\)/g;
  let match;
  while ((match = eventRegex.exec(text)) !== null) {
    const eventName = match[1];
    if (schema.events && !(eventName in schema.events)) {
      diagnostics.push({
        range: doc.positionAt(match.index),
        message: `Unknown event '${eventName}'. Known events: ${Object.keys(schema.events || {}).join(', ') || 'none'}`,
        severity: DiagnosticSeverity.Warning,
        source: 'barracuda-luamc',
      });
    }
  }

  connection.sendDiagnostics({ uri: doc.uri, diagnostics });
});

// Completion for events
connection.onCompletion((params: CompletionParams): CompletionItem[] => {
  const doc = documents.get(params.textDocument.uri);
  if (!doc) return [];

  const offset = doc.offsetAt(params.position);
  const text = doc.getText();
  const start = Math.max(0, offset - 100);
  const before = text.substring(start, offset);

  // Complete after Barracuda.on("...
  const onMatch = /Barracuda\.on\("([^"]*)$/;
  if (onMatch.test(before)) {
    const prefix = RegExp.$1;
    return Object.keys(schema.events || {}).map((name: string) => ({
      label: name,
      kind: CompletionItemKind.Event,
      insertText: name,
      detail: 'Barracuda event',
    }));
  }

  // Complete after Barracuda.
  const apiMatch = /Barracuda\.([a-z_]*)$/;
  if (apiMatch.test(before)) {
    const prefix = RegExp.$1;
    const api = ['on', 'emit', 'emit_sync', 'log', 'schedule', 'schedule_repeating', 'cancel_timer'];
    return api.filter((a: string) => a.startsWith(prefix)).map((name: string) => ({
      label: name,
      kind: CompletionItemKind.Method,
      insertText: name,
      detail: 'Barracuda API',
    }));
  }

  return [];
});

// Hover for events
connection.onHover((params: HoverParams): Hover | null => {
  const doc = documents.get(params.textDocument.uri);
  if (!doc) return null;

  const offset = doc.offsetAt(params.position);
  const text = doc.getText();
  const start = Math.max(0, offset - 50);
  const before = text.substring(start, offset);

  const onMatch = /Barracuda\.on\("([^"]+)"$/;
  const m = before.match(onMatch);
  if (m && schema.events) {
    const eventName = m[1];
    const def = schema.events[eventName];
    if (def) {
      const fields = Object.entries(def as any)
        .map(([k, v]: [string, any]) => `  ${k}: ${v}`)
        .join('\n');
      return {
        contents: `**Event: ${eventName}**\n\`\`\`\n${fields}\n\`\`\``,
      };
    }
  }

  return null;
});

documents.listen(connection);
connection.listen();