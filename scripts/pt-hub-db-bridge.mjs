import {execFileSync, spawn} from "node:child_process";
import {accessSync, constants} from "node:fs";
import {createServer} from "node:net";

// Some local Docker engines rewrite published addresses. Keep Postgres entirely
// unpublished and use local Docker exec for the disposable test connection.
// No PATH lookup or caller-supplied executable for this local Docker adapter.
const docker = ["/usr/bin/docker", "/opt/homebrew/bin/docker",
    "/usr/local/bin/docker"].find(
    (candidate) => {
        try {
            accessSync(candidate, constants.X_OK);
            return true;
        } catch {
            return false;
        }
    },
);
if (!docker) {
    throw new Error(
        "Install Docker in a standard system or Homebrew location.");
}
const dockerOptions = {env: {...process.env, PATH: "/usr/bin:/bin"}};
const [container, spareCount = "0"] = process.argv.slice(2);
if (!/^[a-f0-9]{64}$/.test(container ?? "")) {
    throw new Error("Expected the disposable container ID.");
}
if (!/^\d{1,2}$/.test(spareCount)) {
    throw new Error("Expected at most two digits for the number of spare connections.");
}
const label = execFileSync(
    docker,
    ["inspect", "--format",
        '{{index .Config.Labels "dev.dallay.pt-hub-smoke"}}', container],
    {...dockerOptions, encoding: "utf8"},
).trim();
if (label !== "true") {
    throw new Error("Only the smoke database can be used.");
}

// Starting `docker exec` sometimes stalls for about five seconds, as long as a Rust test waits for its
// connection. Spare processes start ahead of time and reach Postgres only once a client takes them.
const spares = new Set();

function startProxy() {
    const proxy = spawn(docker,
        ["exec", "-i", container, "sh", "-c",
            "read -r _ && exec nc 127.0.0.1 5432"], {
            ...dockerOptions,
            stdio: ["pipe", "pipe", "ignore"],
        });
    proxy.on("error", () => spares.delete(proxy));
    proxy.on("exit", () => spares.delete(proxy));
    proxy.stdin.on("error", () => spares.delete(proxy));
    return proxy;
}

function takeProxy() {
    const [spare] = spares;
    const proxy = spare ?? startProxy();
    spares.delete(proxy);
    fillSpares();
    proxy.stdin.write("\n");
    return proxy;
}

function fillSpares() {
    while (spares.size < Number(spareCount)) {
        spares.add(startProxy());
    }
}

fillSpares();

const sockets = new Set();
const server = createServer((socket) => {
    sockets.add(socket);
    const proxy = takeProxy();
    socket.pipe(proxy.stdin);
    proxy.stdout.pipe(socket);
    socket.on("error", () => socket.destroy());
    proxy.stdin.on("error", () => socket.destroy());
    proxy.on("error", () => socket.destroy());
    proxy.on("exit", () => socket.end());
    socket.on("close", () => {
        sockets.delete(socket);
        proxy.kill();
    });
});

for (const signal of ["SIGINT", "SIGTERM"]) {
    process.on(signal, () => {
        for (const socket of sockets) {
            socket.destroy();
        }
        for (const spare of spares) {
            spare.kill();
        }
        server.close();
    });
}
server.listen(0, "127.0.0.1",
    () => process.stdout.write(String(server.address().port)));
