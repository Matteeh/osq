import type { ProxyOptions } from 'vite';

/** Where `osq serve` answers unless `OSQ_DEV_SERVER` names another address. */
export const DEFAULT_DEV_SERVER = 'http://127.0.0.1:4173';

/**
 * The proxy that lets `pnpm --filter @osq/ui dev` show the project a running
 * `osq serve` reads. The server only trusts its own address, so the page's own
 * origin is sent as the server's. Any other origin passes through, and the
 * server refuses it as before.
 *
 * @scenario web-inspection: Development against a running server
 * @scenario web-inspection: Origins in development
 * @adr 013
 */
export function devProxy(server: string = DEFAULT_DEV_SERVER): Record<string, ProxyOptions> {
  const target = new URL(server).origin;
  return {
    '/api': {
      target,
      changeOrigin: true,
      configure(proxy) {
        proxy.on('proxyReq', (outgoing, incoming) => {
          if (incoming.headers.origin === `http://${incoming.headers.host}`) {
            outgoing.setHeader('origin', target);
          }
        });
      },
    },
  };
}
