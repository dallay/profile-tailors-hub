import { createServer } from "node:http";
import { randomUUID } from "node:crypto";

// Minimal local Resend Domains API stub for disposable smoke runs so newsletter domain
// creation, verification, refresh, and deletion run without external network calls.
const domains = new Map();

function readJson(request) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    request.on("data", (chunk) => chunks.push(chunk));
    request.on("end", () => {
      if (chunks.length === 0) return resolve({});
      try {
        resolve(JSON.parse(Buffer.concat(chunks).toString("utf8")));
      } catch (error) {
        reject(error);
      }
    });
    request.on("error", reject);
  });
}

function sendJson(response, status, payload) {
  response.writeHead(status, { "content-type": "application/json" });
  response.end(JSON.stringify(payload));
}

function sampleRecords(name, status) {
  return [
    {
      record: "SPF",
      name: `send.${name}`,
      type: "TXT",
      value: "v=spf1 include:amazonses.com ~all",
      status,
      ttl: "Auto",
    },
    {
      record: "DKIM",
      name: `resend._domainkey.${name}`,
      type: "TXT",
      value: "p=smoke-test-dkim-key",
      status,
      ttl: "Auto",
    },
  ];
}

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? "/", "http://127.0.0.1");
  if (request.method === "GET" && url.pathname === "/health") {
    return sendJson(response, 200, { ok: true });
  }

  if (request.method === "POST" && url.pathname === "/domains") {
    try {
      const body = await readJson(request);
      const id = `re_dom_${randomUUID().replaceAll("-", "").slice(0, 12)}`;
      const domain = {
        id,
        name: String(body.name ?? ""),
        region: String(body.region ?? "us-east-1"),
        status: "pending",
        records: sampleRecords(String(body.name ?? ""), "not_started"),
      };
      domains.set(id, domain);
      return sendJson(response, 200, domain);
    } catch {
      return sendJson(response, 400, { message: "Invalid JSON payload" });
    }
  }

  const verifyMatch = url.pathname.match(/^\/domains\/([^/]+)\/verify$/);
  if (request.method === "POST" && verifyMatch) {
    const domain = domains.get(verifyMatch[1]);
    if (!domain) return sendJson(response, 404, { message: "Domain not found" });
    domain.status = "verified";
    domain.records = sampleRecords(domain.name, "verified");
    return sendJson(response, 200, { object: "domain", id: domain.id });
  }

  const domainMatch = url.pathname.match(/^\/domains\/([^/]+)$/);
  if (domainMatch) {
    const id = domainMatch[1];
    const domain = domains.get(id);
    if (!domain) return sendJson(response, 404, { message: "Domain not found" });
    if (request.method === "GET") {
      return sendJson(response, 200, domain);
    }
    if (request.method === "DELETE") {
      domains.delete(id);
      return sendJson(response, 200, { object: "domain", id, deleted: true });
    }
  }

  return sendJson(response, 404, { message: "Not found" });
});

for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, () => server.close());
}

server.listen(0, "127.0.0.1", () => {
  process.stdout.write(String(server.address().port));
});
