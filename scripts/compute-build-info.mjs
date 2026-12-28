#!/usr/bin/env node
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {dirname, resolve} from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");

function gitShortSha() {
    const suppliedSha = process.env.GIT_SHA?.trim();
    if (suppliedSha) {
        return suppliedSha.slice(0, 7);
    }
    try {
        return execFileSync("/usr/bin/git", ["rev-parse", "--short", "HEAD"], {cwd: root})
            .toString()
            .trim();
    } catch {
        return "local";
    }
}

function packageVersion(pkgJsonPath) {
    try {
        const pkg = JSON.parse(readFileSync(pkgJsonPath, "utf8"));
        return pkg.version ?? "0.0.0";
    } catch {
        return "0.0.0";
    }
}

function buildTimestamp(sourceDateEpoch) {
    if (sourceDateEpoch !== undefined && sourceDateEpoch !== null) {
        const seconds = Number(sourceDateEpoch);
        if (!Number.isSafeInteger(seconds) || seconds < 0) {
            throw new RangeError("SOURCE_DATE_EPOCH must be a non-negative integer.");
        }
        return new Date(seconds * 1000).toISOString();
    }

    try {
        const commitTime = execFileSync("/usr/bin/git", ["show", "-s", "--format=%cI", "HEAD"], {
            cwd: root,
        })
            .toString()
            .trim();
        return new Date(commitTime).toISOString();
    } catch {
        return new Date(0).toISOString();
    }
}

/**
 * Computes frontend build metadata for a package.
 *
 * The package version falls back to `0.0.0` when the file cannot be read or
 * parsed, or when its version is missing. The Git revision uses the first seven
 * characters of `GIT_SHA`, then the repository's current revision, and finally
 * `local`. The build time uses `SOURCE_DATE_EPOCH`, then the current commit time,
 * and finally the Unix epoch, in that order.
 */
export function computeBuildInfo(pkgJsonPath, {sourceDateEpoch = process.env.SOURCE_DATE_EPOCH} = {}) {
    return {
        version: packageVersion(pkgJsonPath),
        gitSha: gitShortSha(),
        buildTime: buildTimestamp(sourceDateEpoch),
    };
}

if (import.meta.url === `file://${process.argv[1]}`) {
    const info = computeBuildInfo(resolve(root, "package.json"));
    process.stdout.write(JSON.stringify(info));
}
