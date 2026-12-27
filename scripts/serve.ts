/// <reference lib="deno.ns" />
// Serves dist/ on this Mac only, telling the browser to keep nothing. Started by ./scripts/dev.

// Its argument is the port; 0 takes any that is free.
const port = Number(Deno.args[0] ?? 4173);
const root = new URL("../dist/", import.meta.url);
const types: Record<string, string> = {
  html: "text/html; charset=utf-8",
  css: "text/css",
  js: "text/javascript",
  map: "application/json",
  wasm: "application/wasm",
};

// To stdout, where the page's test reads the port; Deno's own message goes to stderr.
const onListen = ({ hostname, port }: Deno.NetAddr) => console.log(`http://${hostname}:${port}/`);

Deno.serve({ hostname: "127.0.0.1", port, onListen }, async (request) => {
  // URL resolves any "..", so a path can't lead out of the folder.
  const { pathname } = new URL(request.url);
  const name = pathname === "/" ? "index.html" : pathname.slice(1);
  const type = types[name.split(".").pop() ?? ""];
  try {
    const { readable } = await Deno.open(new URL(name, root));
    return new Response(readable, {
      headers: { "content-type": type ?? "application/octet-stream", "cache-control": "no-store" },
    });
  } catch (error) {
    if (!(error instanceof Deno.errors.NotFound)) throw error;
    return new Response("not found", { status: 404 });
  }
});
