import assert from 'node:assert/strict';
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import { devProxy } from '../packages/ui/dev-proxy.js';
import type * as Vite from '../packages/ui/node_modules/vite/dist/node/index.js';

const UI = path.resolve(fileURLToPath(new URL('../packages/ui', import.meta.url)));

interface Seen {
  readonly url?: string;
  readonly host?: string;
  readonly origin?: string;
}

/** Send one request through the dev server; say what the osq server behind it got. */
async function throughDevServer(url: string, origin?: (own: string) => string) {
  const seen: Seen[] = [];
  const osq = http.createServer((request, response) => {
    const { host, origin: from } = request.headers;
    seen.push({ url: request.url, host, origin: from });
    response.end('{"from":"osq serve"}');
  });
  await new Promise<void>((resolve) => osq.listen(0, '127.0.0.1', resolve));
  const target = `http://127.0.0.1:${(osq.address() as AddressInfo).port}`;
  const entry = pathToFileURL(path.join(UI, 'node_modules', 'vite', 'dist', 'node', 'index.js'));
  const vite = (await import(entry.href)) as typeof Vite;
  const dev = await vite.createServer({
    root: UI,
    configFile: false,
    logLevel: 'silent',
    server: { host: '127.0.0.1', port: 0, hmr: false, watch: null, proxy: devProxy(target) },
    optimizeDeps: { noDiscovery: true },
  });
  try {
    await dev.listen();
    const own = `http://127.0.0.1:${(dev.httpServer?.address() as AddressInfo).port}`;
    const headers: Record<string, string> = origin ? { origin: origin(own) } : {};
    const answer = await fetch(`${own}${url}`, { headers });
    return { body: await answer.text(), seen, target };
  } finally {
    await dev.close();
    osq.closeAllConnections();
    osq.close();
  }
}

scenario(
  'web-inspection',
  'Development against a running server',
  { covers: throughDevServer },
  async ({ run, then }) => {
    const { body, seen, target } = await run('/api/inbox');
    await then('the answer is the one `osq serve` gave, asked for under its own address', () => {
      assert.equal(body, '{"from":"osq serve"}');
      assert.deepEqual(
        seen.map(({ url, host }) => [url, `http://${host}`]),
        [['/api/inbox', target]],
      );
    });
  },
);

scenario(
  'web-inspection',
  'Origins in development',
  { covers: throughDevServer },
  async ({ run, then }) => {
    const own = await run('/api/actions', (page) => page);
    const other = await run('/api/actions', () => 'http://evil.example');
    await then("the page's own origin reaches the server as the server's address", () =>
      assert.equal(own.seen[0]?.origin, own.target),
    );
    await then('any other origin reaches it unchanged', () =>
      assert.equal(other.seen[0]?.origin, 'http://evil.example'),
    );
  },
);
