import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';

const port = Number(process.env.PORT || 4182);

createServer(async (req, res) => {
  const path = req.url.split('?')[0];
  if (req.method !== 'GET' || (path !== '/' && path !== '/index.html')) {
    res.writeHead(404).end();
    return;
  }
  try {
    const page = await readFile(new URL('./dist/index.html', import.meta.url));
    res.writeHead(200, {'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store'}).end(page);
  } catch {
    res.writeHead(503).end('Build the preview first');
  }
}).listen(port, '127.0.0.1', () => console.log(`http://127.0.0.1:${port}/`));
